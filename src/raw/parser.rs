use crate::{
    error::RuvaError,
    raw::{
        CLASS_FILE_MAGIC, attribute_info::RawAttributeInfo, class_file::RawClassFile,
        constant_pool_info::RawConstantPoolInfo, field_info::RawFieldInfo,
        method_info::RawMethodInfo,
    },
    reader::ByteReader,
};

pub struct RawParser<'a> {
    reader: ByteReader<'a>,
}

impl<'a> RawParser<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            reader: ByteReader::new(bytes),
        }
    }

    pub fn parse_class(&mut self) -> Result<RawClassFile, RuvaError> {
        let magic = self.reader.read_u4()?;
        if magic != CLASS_FILE_MAGIC {
            return Err(RuvaError::InvalidMagic(magic));
        }

        let minor = self.reader.read_u2()?;
        let major = self.reader.read_u2()?;
        let constant_pool_count = self.reader.read_u2()?;
        let constant_pool = self.parse_constant_pool(constant_pool_count)?;

        let access_flags = self.reader.read_u2()?;
        let this_class = self.reader.read_u2()?;
        let super_class = self.reader.read_u2()?;

        let interfaces = self.parse_interfaces()?;
        let fields = self.parse_fields()?;
        let methods = self.parse_methods()?;
        let attributes = self.parse_attributes()?;

        if !self.reader.is_eof() {
            return Err(RuvaError::Message(
                "failed to parse all bytes of class file".into(),
            ));
        }

        Ok(RawClassFile {
            magic,
            minor,
            major,
            constant_pool,
            access_flags,
            this_class,
            super_class,
            interfaces,
            fields,
            methods,
            attributes,
        })
    }

    fn parse_constant_pool(
        &mut self,
        constant_pool_count: u16,
    ) -> Result<Vec<RawConstantPoolInfo>, RuvaError> {
        let mut constant_pool = Vec::with_capacity(constant_pool_count as usize);
        let mut i = 1;

        constant_pool.push(RawConstantPoolInfo::Unusable);

        while i < constant_pool_count {
            let tag = self.reader.read_u1()?;

            let entry = match tag {
                1 => {
                    let length = self.reader.read_u2()? as usize;
                    let bytes = self.reader.read_n(length)?.to_vec();
                    RawConstantPoolInfo::Utf8 { bytes }
                }
                3 => RawConstantPoolInfo::Integer {
                    bytes: self.reader.read_exact::<4>()?,
                },
                4 => RawConstantPoolInfo::Float {
                    bytes: self.reader.read_exact::<4>()?,
                },
                5 => RawConstantPoolInfo::Long {
                    bytes: self.reader.read_exact::<8>()?,
                },
                6 => RawConstantPoolInfo::Double {
                    bytes: self.reader.read_exact::<8>()?,
                },
                7 => RawConstantPoolInfo::Class {
                    name_index: self.reader.read_u2()?,
                },
                8 => RawConstantPoolInfo::String {
                    string_index: self.reader.read_u2()?,
                },
                9 => RawConstantPoolInfo::Fieldref {
                    class_index: self.reader.read_u2()?,
                    name_and_type_index: self.reader.read_u2()?,
                },
                10 => RawConstantPoolInfo::Methodref {
                    class_index: self.reader.read_u2()?,
                    name_and_type_index: self.reader.read_u2()?,
                },
                11 => RawConstantPoolInfo::InterfaceMethodref {
                    class_index: self.reader.read_u2()?,
                    name_and_type_index: self.reader.read_u2()?,
                },
                12 => RawConstantPoolInfo::NameAndType {
                    name_index: self.reader.read_u2()?,
                    descriptor_index: self.reader.read_u2()?,
                },
                15 => RawConstantPoolInfo::MethodHandle {
                    reference_kind: self.reader.read_u1()?,
                    reference_index: self.reader.read_u2()?,
                },
                16 => RawConstantPoolInfo::MethodType {
                    descriptor_index: self.reader.read_u2()?,
                },
                17 => RawConstantPoolInfo::Dynamic {
                    bootstrap_method_attr_index: self.reader.read_u2()?,
                    name_and_type_index: self.reader.read_u2()?,
                },
                18 => RawConstantPoolInfo::InvokeDynamic {
                    bootstrap_method_attr_index: self.reader.read_u2()?,
                    name_and_type_index: self.reader.read_u2()?,
                },
                19 => RawConstantPoolInfo::Module {
                    name_index: self.reader.read_u2()?,
                },
                20 => RawConstantPoolInfo::Package {
                    name_index: self.reader.read_u2()?,
                },
                _ => {
                    return Err(RuvaError::UnknownConstantPoolTag {
                        tag,
                        at: self.reader.position().saturating_sub(1),
                    });
                }
            };

            let takes_two_slots = matches!(
                entry,
                RawConstantPoolInfo::Long { .. } | RawConstantPoolInfo::Double { .. }
            );

            constant_pool.push(entry);
            i += 1;

            if takes_two_slots {
                constant_pool.push(RawConstantPoolInfo::Unusable);
                i += 1;
            }
        }

        Ok(constant_pool)
    }

    fn parse_interfaces(&mut self) -> Result<Vec<u16>, RuvaError> {
        let count = self.reader.read_u2()?;
        let mut interfaces = Vec::with_capacity(count as usize);

        for _ in 0..count {
            interfaces.push(self.reader.read_u2()?);
        }

        Ok(interfaces)
    }

    fn parse_fields(&mut self) -> Result<Vec<RawFieldInfo>, RuvaError> {
        let count = self.reader.read_u2()?;
        let mut fields = Vec::with_capacity(count as usize);

        for _ in 0..count {
            fields.push(RawFieldInfo {
                access_flags: self.reader.read_u2()?,
                name_index: self.reader.read_u2()?,
                descriptor_index: self.reader.read_u2()?,
                attributes: self.parse_attributes()?,
            });
        }

        Ok(fields)
    }

    fn parse_methods(&mut self) -> Result<Vec<RawMethodInfo>, RuvaError> {
        let count = self.reader.read_u2()?;
        let mut methods = Vec::with_capacity(count as usize);

        for _ in 0..count {
            methods.push(RawMethodInfo {
                access_flags: self.reader.read_u2()?,
                name_index: self.reader.read_u2()?,
                descriptor_index: self.reader.read_u2()?,
                attributes: self.parse_attributes()?,
            });
        }

        Ok(methods)
    }

    fn parse_attributes(&mut self) -> Result<Vec<RawAttributeInfo>, RuvaError> {
        let count = self.reader.read_u2()?;
        let mut attributes = Vec::with_capacity(count as usize);

        for _ in 0..count {
            let name_index = self.reader.read_u2()?;
            let length = self.reader.read_u4()? as usize;
            let info = self.reader.read_n(length)?.to_vec();

            attributes.push(RawAttributeInfo { name_index, info });
        }

        Ok(attributes)
    }
}

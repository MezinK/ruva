use crate::{
    class_file::{
        RawClassFile, attribute_info::RawAttributeInfo, constant_pool::RawConstantPoolInfo,
        field_info::RawFieldInfo, method_info::RawMethodInfo,
    },
    error::RuvaError,
};

const CLASS_FILE_MAGIC: u32 = 0xCAFEBABE;

pub struct RawParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> RawParser<'a> {
    fn read_exact<const N: usize>(&mut self) -> Result<[u8; N], RuvaError> {
        if self.pos + N > self.bytes.len() {
            return Err(RuvaError::UnexpectedEof {
                at: self.pos,
                needed: N,
                available: self.bytes.len().saturating_sub(self.pos),
            });
        }

        let out: [u8; N] = self.bytes[self.pos..self.pos + N]
            .try_into()
            .expect("slice length must match");

        self.pos += N;
        Ok(out)
    }

    fn read_u1(&mut self) -> Result<u8, RuvaError> {
        Ok(self.read_exact::<1>()?[0])
    }

    fn read_u2(&mut self) -> Result<u16, RuvaError> {
        Ok(u16::from_be_bytes(self.read_exact::<2>()?))
    }

    fn read_u4(&mut self) -> Result<u32, RuvaError> {
        Ok(u32::from_be_bytes(self.read_exact::<4>()?))
    }

    fn read_n(&mut self, n: usize) -> Result<&[u8], RuvaError> {
        if self.pos + n > self.bytes.len() {
            return Err(RuvaError::UnexpectedEof {
                at: self.pos,
                needed: n,
                available: self.bytes.len().saturating_sub(self.pos),
            });
        }

        let out = &self.bytes[self.pos..self.pos + n];
        self.pos += n;

        Ok(out)
    }

    fn parse_many<T>(
        &mut self,
        count: u16,
        mut parse_one: impl FnMut(&mut Self) -> Result<T, RuvaError>,
    ) -> Result<Vec<T>, RuvaError> {
        let mut items = Vec::with_capacity(count as usize);

        for _ in 0..count {
            items.push(parse_one(self)?);
        }

        Ok(items)
    }

    fn parse_constant_pool(
        &mut self,
        constant_pool_count: u16,
    ) -> Result<Vec<RawConstantPoolInfo>, RuvaError> {
        let mut constant_pool = Vec::with_capacity(constant_pool_count as usize);
        let mut i = 1;

        constant_pool.push(RawConstantPoolInfo::Unusable);

        while i < constant_pool_count {
            let tag = self.read_u1()?;

            let entry = match tag {
                1 => {
                    let length = self.read_u2()? as usize;
                    let bytes = self.read_n(length)?.to_vec();
                    RawConstantPoolInfo::Utf8 { bytes }
                }
                3 => RawConstantPoolInfo::Integer {
                    bytes: self.read_exact::<4>()?,
                },
                4 => RawConstantPoolInfo::Float {
                    bytes: self.read_exact::<4>()?,
                },
                5 => RawConstantPoolInfo::Long {
                    bytes: self.read_exact::<8>()?,
                },
                6 => RawConstantPoolInfo::Double {
                    bytes: self.read_exact::<8>()?,
                },
                7 => RawConstantPoolInfo::Class {
                    name_index: self.read_u2()?,
                },
                8 => RawConstantPoolInfo::String {
                    string_index: self.read_u2()?,
                },
                9 => RawConstantPoolInfo::Fieldref {
                    class_index: self.read_u2()?,
                    name_and_type_index: self.read_u2()?,
                },
                10 => RawConstantPoolInfo::Methodref {
                    class_index: self.read_u2()?,
                    name_and_type_index: self.read_u2()?,
                },
                11 => RawConstantPoolInfo::InterfaceMethodref {
                    class_index: self.read_u2()?,
                    name_and_type_index: self.read_u2()?,
                },
                12 => RawConstantPoolInfo::NameAndType {
                    name_index: self.read_u2()?,
                    descriptor_index: self.read_u2()?,
                },
                15 => RawConstantPoolInfo::MethodHandle {
                    reference_kind: self.read_u1()?,
                    reference_index: self.read_u2()?,
                },
                16 => RawConstantPoolInfo::MethodType {
                    descriptor_index: self.read_u2()?,
                },
                17 => RawConstantPoolInfo::Dynamic {
                    bootstrap_method_attr_index: self.read_u2()?,
                    name_and_type_index: self.read_u2()?,
                },
                18 => RawConstantPoolInfo::InvokeDynamic {
                    bootstrap_method_attr_index: self.read_u2()?,
                    name_and_type_index: self.read_u2()?,
                },
                19 => RawConstantPoolInfo::Module {
                    name_index: self.read_u2()?,
                },
                20 => RawConstantPoolInfo::Package {
                    name_index: self.read_u2()?,
                },
                _ => {
                    return Err(RuvaError::UnknownConstantPoolTag {
                        tag,
                        at: self.pos - 1,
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

    fn parse_interface(&mut self) -> Result<u16, RuvaError> {
        self.read_u2()
    }

    fn parse_interfaces(&mut self, interfaces_count: u16) -> Result<Vec<u16>, RuvaError> {
        self.parse_many(interfaces_count, Self::parse_interface)
    }

    fn parse_attribute(&mut self) -> Result<RawAttributeInfo, RuvaError> {
        let attribute_name_index = self.read_u2()?;
        let attribute_length = self.read_u4()?;
        let info = self.read_n(attribute_length as usize)?;

        Ok(RawAttributeInfo {
            attribute_name_index,
            attribute_length,
            info: info.to_vec(),
        })
    }

    fn parse_attributes(
        &mut self,
        attributes_count: u16,
    ) -> Result<Vec<RawAttributeInfo>, RuvaError> {
        self.parse_many(attributes_count, Self::parse_attribute)
    }

    fn parse_field(&mut self) -> Result<RawFieldInfo, RuvaError> {
        let access_flags = self.read_u2()?;
        let name_index = self.read_u2()?;
        let descriptor_index = self.read_u2()?;
        let attributes_count = self.read_u2()?;
        let attributes = self.parse_attributes(attributes_count)?;

        Ok(RawFieldInfo {
            access_flags,
            name_index,
            descriptor_index,
            attributes_count,
            attributes,
        })
    }

    fn parse_fields(&mut self, fields_count: u16) -> Result<Vec<RawFieldInfo>, RuvaError> {
        self.parse_many(fields_count, Self::parse_field)
    }

    fn parse_method(&mut self) -> Result<RawMethodInfo, RuvaError> {
        let access_flags = self.read_u2()?;
        let name_index = self.read_u2()?;
        let descriptor_index = self.read_u2()?;
        let attributes_count = self.read_u2()?;
        let attributes = self.parse_attributes(attributes_count)?;

        Ok(RawMethodInfo {
            access_flags,
            name_index,
            descriptor_index,
            attributes_count,
            attributes,
        })
    }

    fn parse_methods(&mut self, methods_count: u16) -> Result<Vec<RawMethodInfo>, RuvaError> {
        self.parse_many(methods_count, Self::parse_method)
    }

    pub fn new(bytes: &'a [u8]) -> Self {
        RawParser { bytes, pos: 0 }
    }

    pub fn parse_class(&mut self) -> Result<RawClassFile, RuvaError> {
        let magic = self.read_u4()?;

        if magic != CLASS_FILE_MAGIC {
            return Err(RuvaError::InvalidMagic(magic));
        }

        let minor = self.read_u2()?;
        let major = self.read_u2()?;

        let constant_pool_count = self.read_u2()?;
        let constant_pool = self.parse_constant_pool(constant_pool_count)?;

        let access_flags = self.read_u2()?;
        let this_class = self.read_u2()?;
        let super_class = self.read_u2()?;

        let interfaces_count = self.read_u2()?;
        let interfaces = self.parse_interfaces(interfaces_count)?;

        let fields_count = self.read_u2()?;
        let fields = self.parse_fields(fields_count)?;

        let methods_count = self.read_u2()?;
        let methods = self.parse_methods(methods_count)?;

        let attributes_count = self.read_u2()?;
        let attributes = self.parse_attributes(attributes_count)?;

        Ok(RawClassFile {
            magic,
            minor,
            major,
            constant_pool_count,
            constant_pool,
            access_flags,
            this_class,
            super_class,
            interfaces_count,
            interfaces,
            fields_count,
            fields,
            methods_count,
            methods,
            attributes_count,
            attributes,
        })
    }
}

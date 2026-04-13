use crate::{class_file::constant_pool::RawConstantPoolInfo, error::RuvaError};

pub struct ConstantPool<'a> {
    entries: &'a [RawConstantPoolInfo],
}

impl<'a> ConstantPool<'a> {
    pub fn new(entries: &'a [RawConstantPoolInfo]) -> Self {
        Self { entries }
    }

    fn unexpected_type(
        index: u16,
        expected: &'static str,
        actual: &RawConstantPoolInfo,
    ) -> RuvaError {
        RuvaError::UnexpectedConstantPoolType {
            index: index as usize,
            expected,
            actual: actual.tag_name(),
        }
    }

    fn resolve_member_ref(
        &self,
        class_index: u16,
        name_and_type_index: u16,
    ) -> Result<(String, NameAndTypeRef), RuvaError> {
        let class_name = self.class_name(class_index)?;
        let name_and_type = self.name_and_type(name_and_type_index)?;

        Ok((class_name, name_and_type))
    }

    pub fn entry(&self, index: u16) -> Result<&RawConstantPoolInfo, RuvaError> {
        if index == 0 {
            return Err(RuvaError::InvalidConstantPoolIndex(0));
        }

        match self.entries.get(index as usize) {
            Some(RawConstantPoolInfo::Unusable) => Err(RuvaError::InvalidConstantPoolIndex(index)),
            Some(entry) => Ok(entry),
            None => Err(RuvaError::InvalidConstantPoolIndex(index)),
        }
    }

    pub fn utf8_bytes(&self, index: u16) -> Result<&[u8], RuvaError> {
        match self.entry(index)? {
            RawConstantPoolInfo::Utf8 { bytes } => Ok(bytes),
            other => Err(Self::unexpected_type(index, "Utf8", other)),
        }
    }

    pub fn utf8_string(&self, index: u16) -> Result<String, RuvaError> {
        let bytes = self.utf8_bytes(index)?;
        String::from_utf8(bytes.to_vec()).map_err(|e| RuvaError::InvalidUtf8(e))
    }

    pub fn class_name_index(&self, index: u16) -> Result<u16, RuvaError> {
        match self.entry(index)? {
            RawConstantPoolInfo::Class { name_index } => Ok(*name_index),
            other => Err(Self::unexpected_type(index, "Class", other)),
        }
    }

    pub fn class_name(&self, index: u16) -> Result<String, RuvaError> {
        let name_index = self.class_name_index(index)?;
        self.utf8_string(name_index)
    }

    pub fn name_and_type(&self, index: u16) -> Result<NameAndTypeRef, RuvaError> {
        let (name_index, descriptor_index) = match self.entry(index)? {
            RawConstantPoolInfo::NameAndType {
                name_index,
                descriptor_index,
            } => (*name_index, *descriptor_index),
            other => {
                return Err(Self::unexpected_type(index, "NameAndType", other));
            }
        };

        let name = self.utf8_string(name_index)?;
        let descriptor = self.utf8_string(descriptor_index)?;

        Ok(NameAndTypeRef { name, descriptor })
    }

    pub fn field_ref(&self, index: u16) -> Result<FieldRef, RuvaError> {
        let (class_index, name_and_type_index) = match self.entry(index)? {
            RawConstantPoolInfo::Fieldref {
                class_index,
                name_and_type_index,
            } => (*class_index, *name_and_type_index),
            other => {
                return Err(Self::unexpected_type(index, "Fieldref", other));
            }
        };

        let (class_name, NameAndTypeRef { name, descriptor }) =
            self.resolve_member_ref(class_index, name_and_type_index)?;

        Ok(FieldRef {
            class_name,
            name,
            descriptor,
        })
    }

    pub fn method_ref(&self, index: u16) -> Result<MethodRef, RuvaError> {
        let (class_index, name_and_type_index) = match self.entry(index)? {
            RawConstantPoolInfo::Methodref {
                class_index,
                name_and_type_index,
            } => (*class_index, *name_and_type_index),
            other => {
                return Err(Self::unexpected_type(index, "Methodref", other));
            }
        };

        let (class_name, NameAndTypeRef { name, descriptor }) =
            self.resolve_member_ref(class_index, name_and_type_index)?;

        Ok(MethodRef {
            class_name,
            name,
            descriptor,
        })
    }

    pub fn interface_method_ref(&self, index: u16) -> Result<MethodRef, RuvaError> {
        let (class_index, name_and_type_index) = match self.entry(index)? {
            RawConstantPoolInfo::InterfaceMethodref {
                class_index,
                name_and_type_index,
            } => (*class_index, *name_and_type_index),
            other => {
                return Err(Self::unexpected_type(index, "InterfaceMethodref", other));
            }
        };

        let (class_name, NameAndTypeRef { name, descriptor }) =
            self.resolve_member_ref(class_index, name_and_type_index)?;
        Ok(MethodRef {
            class_name,
            name,
            descriptor,
        })
    }

    pub fn string(&self, index: u16) -> Result<String, RuvaError> {
        let string_index = match self.entry(index)? {
            RawConstantPoolInfo::String { string_index } => *string_index,
            other => {
                return Err(Self::unexpected_type(index, "String", other));
            }
        };

        Ok(self.utf8_string(string_index)?)
    }

    pub fn integer(&self, index: u16) -> Result<i32, RuvaError> {
        match self.entry(index)? {
            RawConstantPoolInfo::Integer { bytes } => Ok(i32::from_be_bytes(*bytes)),
            other => Err(Self::unexpected_type(index, "Integer", other)),
        }
    }

    pub fn float(&self, index: u16) -> Result<f32, RuvaError> {
        match self.entry(index)? {
            RawConstantPoolInfo::Float { bytes } => Ok(f32::from_bits(u32::from_be_bytes(*bytes))),
            other => Err(Self::unexpected_type(index, "Float", other)),
        }
    }

    pub fn long(&self, index: u16) -> Result<i64, RuvaError> {
        match self.entry(index)? {
            RawConstantPoolInfo::Long { bytes } => Ok(i64::from_be_bytes(*bytes)),
            other => Err(Self::unexpected_type(index, "Long", other)),
        }
    }

    pub fn double(&self, index: u16) -> Result<f64, RuvaError> {
        match self.entry(index)? {
            RawConstantPoolInfo::Double { bytes } => Ok(f64::from_bits(u64::from_be_bytes(*bytes))),
            other => Err(Self::unexpected_type(index, "Double", other)),
        }
    }

    pub fn method_handle(&self, index: u16) -> Result<MethodHandleRef, RuvaError> {
        match self.entry(index)? {
            RawConstantPoolInfo::MethodHandle {
                reference_kind,
                reference_index,
            } => Ok(MethodHandleRef {
                reference_kind: *reference_kind,
                reference_index: *reference_index,
            }),
            other => Err(Self::unexpected_type(index, "MethodHandle", other)),
        }
    }

    pub fn method_type(&self, index: u16) -> Result<MethodTypeRef, RuvaError> {
        let descriptor_index = match self.entry(index)? {
            RawConstantPoolInfo::MethodType { descriptor_index } => descriptor_index,
            other => {
                return Err(Self::unexpected_type(index, "MethodType", other));
            }
        };

        Ok(MethodTypeRef {
            descriptor: self.utf8_string(*descriptor_index)?,
        })
    }

    pub fn dynamic(&self, index: u16) -> Result<DynamicRef, RuvaError> {
        let (bootstrap_method_attr_index, name_and_type_index) = match self.entry(index)? {
            RawConstantPoolInfo::Dynamic {
                bootstrap_method_attr_index,
                name_and_type_index,
            } => (*bootstrap_method_attr_index, *name_and_type_index),
            other => {
                return Err(Self::unexpected_type(index, "Dynamic", other));
            }
        };

        let NameAndTypeRef { name, descriptor } = self.name_and_type(name_and_type_index)?;
        Ok(DynamicRef {
            bootstrap_method_attr_index,
            name,
            descriptor,
        })
    }

    pub fn invoke_dynamic(&self, index: u16) -> Result<DynamicRef, RuvaError> {
        let (bootstrap_method_attr_index, name_and_type_index) = match self.entry(index)? {
            RawConstantPoolInfo::InvokeDynamic {
                bootstrap_method_attr_index,
                name_and_type_index,
            } => (*bootstrap_method_attr_index, *name_and_type_index),
            other => {
                return Err(Self::unexpected_type(index, "InvokeDynamic", other));
            }
        };

        let NameAndTypeRef { name, descriptor } = self.name_and_type(name_and_type_index)?;
        Ok(DynamicRef {
            bootstrap_method_attr_index,
            name,
            descriptor,
        })
    }

    pub fn module(&self, index: u16) -> Result<String, RuvaError> {
        let name_index = match self.entry(index)? {
            RawConstantPoolInfo::Module { name_index } => *name_index,
            other => {
                return Err(Self::unexpected_type(index, "Module", other));
            }
        };

        self.utf8_string(name_index)
    }

    pub fn package(&self, index: u16) -> Result<String, RuvaError> {
        let name_index = match self.entry(index)? {
            RawConstantPoolInfo::Package { name_index } => *name_index,
            other => {
                return Err(Self::unexpected_type(index, "Package", other));
            }
        };

        self.utf8_string(name_index)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameAndTypeRef {
    pub name: String,
    pub descriptor: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRef {
    pub class_name: String,
    pub name: String,
    pub descriptor: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodRef {
    pub class_name: String,
    pub name: String,
    pub descriptor: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodHandleRef {
    pub reference_kind: u8,
    pub reference_index: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodTypeRef {
    pub descriptor: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicRef {
    pub bootstrap_method_attr_index: u16,
    pub name: String,
    pub descriptor: String,
}

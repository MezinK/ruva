use crate::{
    error::RuvaError, raw::constant_pool_info::RawConstantPoolInfo, runtime::member_ref::MemberRef,
};

pub struct ConstantPool<'a> {
    entries: &'a [RawConstantPoolInfo],
}

impl<'a> ConstantPool<'a> {
    pub fn new(entries: &'a [RawConstantPoolInfo]) -> Self {
        Self { entries }
    }

    pub fn utf8_string(&self, index: u16) -> Result<String, RuvaError> {
        let bytes = match self.entry(index)? {
            RawConstantPoolInfo::Utf8 { bytes } => bytes,
            other => return Err(Self::unexpected_type(index, "Utf8", other)),
        };

        String::from_utf8(bytes.to_vec()).map_err(RuvaError::InvalidUtf8)
    }

    pub fn string(&self, index: u16) -> Result<String, RuvaError> {
        let string_index = match self.entry(index)? {
            RawConstantPoolInfo::String { string_index } => *string_index,
            other => return Err(Self::unexpected_type(index, "String", other)),
        };

        self.utf8_string(string_index)
    }

    pub fn integer(&self, index: u16) -> Result<i32, RuvaError> {
        match self.entry(index)? {
            RawConstantPoolInfo::Integer { bytes } => Ok(i32::from_be_bytes(*bytes)),
            other => Err(Self::unexpected_type(index, "Integer", other)),
        }
    }

    pub fn field_ref(&self, index: u16) -> Result<MemberRef, RuvaError> {
        let (class_index, name_and_type_index) = match self.entry(index)? {
            RawConstantPoolInfo::Fieldref {
                class_index,
                name_and_type_index,
            } => (*class_index, *name_and_type_index),
            other => return Err(Self::unexpected_type(index, "Fieldref", other)),
        };

        self.member_ref(class_index, name_and_type_index)
    }

    pub fn method_ref(&self, index: u16) -> Result<MemberRef, RuvaError> {
        let (class_index, name_and_type_index) = match self.entry(index)? {
            RawConstantPoolInfo::Methodref {
                class_index,
                name_and_type_index,
            } => (*class_index, *name_and_type_index),
            other => return Err(Self::unexpected_type(index, "Methodref", other)),
        };

        self.member_ref(class_index, name_and_type_index)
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

    fn member_ref(
        &self,
        class_index: u16,
        name_and_type_index: u16,
    ) -> Result<MemberRef, RuvaError> {
        let class_name = self.class_name(class_index)?;
        let (name, descriptor) = self.name_and_type(name_and_type_index)?;

        Ok(MemberRef {
            class_name,
            name,
            descriptor,
        })
    }

    fn class_name(&self, index: u16) -> Result<String, RuvaError> {
        let name_index = match self.entry(index)? {
            RawConstantPoolInfo::Class { name_index } => *name_index,
            other => return Err(Self::unexpected_type(index, "Class", other)),
        };

        self.utf8_string(name_index)
    }

    fn name_and_type(&self, index: u16) -> Result<(String, String), RuvaError> {
        let (name_index, descriptor_index) = match self.entry(index)? {
            RawConstantPoolInfo::NameAndType {
                name_index,
                descriptor_index,
            } => (*name_index, *descriptor_index),
            other => return Err(Self::unexpected_type(index, "NameAndType", other)),
        };

        Ok((
            self.utf8_string(name_index)?,
            self.utf8_string(descriptor_index)?,
        ))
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
}

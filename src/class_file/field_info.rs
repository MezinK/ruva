use crate::class_file::{access_flags::FieldAccessFlags, attribute_info::RawAttributeInfo};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawFieldInfo {
    pub access_flags: FieldAccessFlags,
    pub name_index: u16,
    pub descriptor_index: u16,
    pub attributes_count: u16,
    pub attributes: Vec<RawAttributeInfo>,
}

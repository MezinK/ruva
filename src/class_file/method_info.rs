use crate::class_file::{access_flags::MethodAccessFlags, attribute_info::RawAttributeInfo};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawMethodInfo {
    pub access_flags: MethodAccessFlags,
    pub name_index: u16,
    pub descriptor_index: u16,
    pub attributes_count: u16,
    pub attributes: Vec<RawAttributeInfo>,
}

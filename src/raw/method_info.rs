use crate::raw::attribute_info::RawAttributeInfo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawMethodInfo {
    pub access_flags: u16,
    pub name_index: u16,
    pub descriptor_index: u16,
    pub attributes: Vec<RawAttributeInfo>,
}

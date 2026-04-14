use crate::raw::{
    attribute_info::RawAttributeInfo, constant_pool_info::RawConstantPoolInfo,
    field_info::RawFieldInfo, method_info::RawMethodInfo,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawClassFile {
    pub magic: u32,
    pub minor: u16,
    pub major: u16,
    pub constant_pool: Vec<RawConstantPoolInfo>,
    pub access_flags: u16,
    pub this_class: u16,
    pub super_class: u16,
    pub interfaces: Vec<u16>,
    pub fields: Vec<RawFieldInfo>,
    pub methods: Vec<RawMethodInfo>,
    pub attributes: Vec<RawAttributeInfo>,
}

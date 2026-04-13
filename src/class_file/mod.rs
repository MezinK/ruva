pub mod access_flags;
pub mod attribute_info;
pub mod constant_pool;
pub mod field_info;
pub mod method_info;

use crate::class_file::{
    access_flags::ClassAccessFlags, attribute_info::RawAttributeInfo,
    constant_pool::RawConstantPoolInfo, field_info::RawFieldInfo, method_info::RawMethodInfo,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawClassFile {
    pub magic: u32,
    pub minor: u16,
    pub major: u16,
    pub constant_pool_count: u16,
    pub constant_pool: Vec<RawConstantPoolInfo>,
    pub access_flags: ClassAccessFlags,
    pub this_class: u16,
    pub super_class: u16,
    pub interfaces_count: u16,
    pub interfaces: Vec<u16>,
    pub fields_count: u16,
    pub fields: Vec<RawFieldInfo>,
    pub methods_count: u16,
    pub methods: Vec<RawMethodInfo>,
    pub attributes_count: u16,
    pub attributes: Vec<RawAttributeInfo>,
}

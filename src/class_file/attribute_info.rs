#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawAttributeInfo {
    pub attribute_name_index: u16,
    pub attribute_length: u32,
    pub info: Vec<u8>,
}

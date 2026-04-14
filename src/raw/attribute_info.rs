#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawAttributeInfo {
    pub name_index: u16,
    pub info: Vec<u8>,
}

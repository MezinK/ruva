use crate::{error::RuvaError, reader::ByteReader};

#[derive(Debug)]
pub struct CodeAttribute {
    pub max_stack: u16,
    pub max_locals: u16,
    pub code: Vec<u8>,
}

impl CodeAttribute {
    pub fn parse(info: &[u8]) -> Result<Self, RuvaError> {
        let mut reader = ByteReader::new(info);
        let max_stack = reader.read_u2()?;
        let max_locals = reader.read_u2()?;
        let code_length = reader.read_u4()?;
        let code = reader.read_n(code_length as usize)?.to_vec();

        Ok(Self {
            max_stack,
            max_locals,
            code,
        })
    }
}

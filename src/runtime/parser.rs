use crate::{error::RuvaError, reader::ByteReader, runtime::instruction::Instruction};

pub struct InstructionParser<'a> {
    reader: ByteReader<'a>,
}

impl<'a> InstructionParser<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            reader: ByteReader::new(bytes),
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Instruction>, RuvaError> {
        let mut instructions = Vec::new();

        while !self.reader.is_eof() {
            instructions.push(match self.reader.read_u1()? {
                0x12 => Instruction::Ldc(self.reader.read_u1()?),
                0x2a => Instruction::Aload0,
                0xb1 => Instruction::Return,
                0xb2 => Instruction::GetStatic(self.reader.read_u2()?),
                0xb6 => Instruction::InvokeVirtual(self.reader.read_u2()?),
                0xb7 => Instruction::InvokeSpecial(self.reader.read_u2()?),
                opcode => {
                    return Err(RuvaError::Message(format!(
                        "unsupported opcode: 0x{opcode:02x}"
                    )));
                }
            });
        }

        Ok(instructions)
    }
}

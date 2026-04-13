use std::fmt;

#[derive(Debug)]
pub enum RuvaError {
    UnexpectedEof {
        at: usize,
        needed: usize,
        available: usize,
    },
    InvalidMagic(u32),
    UnknownConstantPoolTag {
        tag: u8,
        at: usize,
    },
    InvalidUtf8(std::string::FromUtf8Error),
    InvalidConstantPoolIndex(u16),
    UnexpectedConstantPoolType {
        index: usize,
        expected: &'static str,
        actual: &'static str,
    },
    Message(String),
}

impl fmt::Display for RuvaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuvaError::UnexpectedEof {
                at,
                needed,
                available,
            } => {
                write!(
                    f,
                    "unexpected EOF at byte {}, needed {} bytes, but only {} available",
                    at, needed, available
                )
            }
            RuvaError::InvalidMagic(magic) => {
                write!(f, "invalid class file magic: 0x{:08x}", magic)
            }
            RuvaError::UnknownConstantPoolTag { tag, at } => {
                write!(f, "unknown constant pool tag: {} at position {}", tag, at)
            }
            RuvaError::InvalidUtf8(err) => {
                write!(f, "invalid UTF-8 in constant pool: {}", err)
            }
            RuvaError::InvalidConstantPoolIndex(index) => {
                write!(f, "invalid constant pool index: {}", index)
            }
            RuvaError::UnexpectedConstantPoolType {
                index,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "expected constant type {} but received {} at index {}",
                    expected, actual, index
                )
            }
            RuvaError::Message(msg) => {
                write!(f, "{msg}")
            }
        }
    }
}

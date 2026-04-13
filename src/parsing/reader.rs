use crate::error::RuvaError;

pub struct ByteReader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> ByteReader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn read_exact<const N: usize>(&mut self) -> Result<[u8; N], RuvaError> {
        if self.pos + N > self.bytes.len() {
            return Err(RuvaError::UnexpectedEof {
                at: self.pos,
                needed: N,
                available: self.bytes.len().saturating_sub(self.pos),
            });
        }

        let out: [u8; N] = self.bytes[self.pos..self.pos + N]
            .try_into()
            .expect("slice length must match");

        self.pos += N;
        Ok(out)
    }

    pub fn read_u1(&mut self) -> Result<u8, RuvaError> {
        Ok(self.read_exact::<1>()?[0])
    }

    pub fn read_u2(&mut self) -> Result<u16, RuvaError> {
        Ok(u16::from_be_bytes(self.read_exact::<2>()?))
    }

    pub fn read_u4(&mut self) -> Result<u32, RuvaError> {
        Ok(u32::from_be_bytes(self.read_exact::<4>()?))
    }

    pub fn read_i1(&mut self) -> Result<i8, RuvaError> {
        Ok(self.read_u1()? as i8)
    }

    pub fn read_i2(&mut self) -> Result<i16, RuvaError> {
        Ok(self.read_u2()? as i16)
    }

    pub fn read_n(&mut self, n: usize) -> Result<&'a [u8], RuvaError> {
        if self.pos + n > self.bytes.len() {
            return Err(RuvaError::UnexpectedEof {
                at: self.pos,
                needed: n,
                available: self.bytes.len().saturating_sub(self.pos),
            });
        }

        let out = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }

    pub fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }
}

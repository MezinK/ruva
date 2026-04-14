#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Aload0,
    InvokeSpecial(u16),
    InvokeVirtual(u16),
    GetStatic(u16),
    Ldc(u8),
    Return,
}

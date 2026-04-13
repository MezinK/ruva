pub enum Instruction {
    Nop,
    IConst(i32),
    Bipush(i8),
    Sipush(i16),

    Ldc(u16),

    ILoad(u16),
    IStore(u16),

    IAdd,
    ISub,
    IMul,
    IDiv,

    GetStatic(u16),
    InvokeVirtual(u16),
    InvokeSpecial(u16),
    InvokeStatic(u16),

    IReturn,
    Return,
}

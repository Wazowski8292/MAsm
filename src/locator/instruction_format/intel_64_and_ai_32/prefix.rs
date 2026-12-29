#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefix {
    // Group 1: lock and repeat
    Loc = 0xF0,
    Repne = 0xF2, // also REPNZ
    Rep = 0xF3,   // also REPE, REPZ

    // Group 2: segment overrides
    Es = 0x26,
    Cs = 0x2E,
    Ss = 0x36,
    Ds = 0x3E,
    Fs = 0x64,
    Gs = 0x65,

    // Group 3
    OperandSize = 0x66,

    // Group 4
    AddressSize = 0x67,
}

impl Prefix {
    pub const BRANCH_NOT_TAKEN: Prefix = Prefix::Cs; // Jcc only
    pub const BRANCH_TAKEN: Prefix = Prefix::Ds;     // Jcc only
    pub const BND: Prefix = Prefix::Repne;           // MPX (obsolete)
}

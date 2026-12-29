//! x86-64 opcode tables and mnemonic-to-bytes lookup.
//!
//! Tables are from Intel SDM Appendix A (A-2 to A-5). Instructions inside
//! groups (Table A-6) and x87 instructions are not included.

#![allow(dead_code, unused_imports, non_camel_case_types, clippy::upper_case_acronyms)]

/// Mandatory prefix column. F2/F3 take priority over 66 when choosing it,
/// except for `P66F2` (CRC32).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pfx {
    None = 0,
    P66 = 1,
    PF3 = 2,
    PF2 = 3,
    P66F2 = 4,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Invalid,
    Insn,
    Prefix,
    /// 0F, 0F 38 or 0F 3A escape.
    Escape,
    /// Extended by ModRM.reg (Table A-6). The number is the Intel group.
    /// Group 1A is stored as `GRP_1A`.
    Group(u8),
    /// x87 coprocessor escape, D8..DF.
    X87,
    ReservedNop,
}

pub const GRP_1A: u8 = 0x1A;

/// Operand codes, as named in section A.2.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    // General purpose and memory
    Eb, Ev, Ew, Ey, Ed, Gb, Gv, Gw, Gy, Gd, Gz, By, M, Ma, Mp, Mw, My, Mb, Md,
    Rd, Cd, Dd, Sw, Ry_Mb, Ry_Mw, Rd_Mb, Rd_Mw,
    // Immediates, offsets, relative and direct addresses
    Ib, Iw, Iv, Iz, Jb, Jz, Ap, Ob, Ov,
    // Implicit
    AL, CL, DX, RAX, EAX, Fv, One, Xb, Xv, Xz, Yb, Yv, Yz,
    /// Byte register in the low 3 opcode bits (extended by REX.B).
    RegB(u8),
    /// 16/32/64-bit register in the low 3 opcode bits (extended by REX.B).
    RegV(u8),
    // MMX
    Pq, Pd, Ppi, Qq, Qd, Qpi, Nq,
    // XMM / YMM
    Vx, Vy, Vq, Vdq, Vqq, Vps, Vpd, Vss, Vsd,
    Hx, Hq, Hdq, Hqq, Hps, Hpd, Hss, Hsd,
    Wx, Wd, Wq, Wdq, Wqq, Wps, Wpd, Wss, Wsd,
    Ux, Uq, Udq, Ups, Upd, Lx,
    Mq, Mx, Mdq, Mps, Mpd,
    Mq_Uq, Udq_Md, Ux_Mq, Ux_Md, Ux_Mw,
}

// Entry flags
pub const I64: u16 = 1 << 0; // invalid in 64-bit mode
pub const O64: u16 = 1 << 1; // only in 64-bit mode
pub const D64: u16 = 1 << 2; // operand size defaults to 64
pub const F64: u16 = 1 << 3; // operand size forced to 64
pub const VEX: u16 = 1 << 4; // VEX form only
pub const V1: u16 = 1 << 5; // VEX.128 and SSE only
/// 66/F2/F3 are not mandatory here: use this entry if the prefixed slot is empty.
pub const ANYPFX: u16 = 1 << 6;
/// Has a ModRM byte even though no listed operand implies it.
pub const MODRM: u16 = 1 << 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub name: &'static str,
    pub ops: &'static [Op],
    pub kind: Kind,
    pub flags: u16,
}

impl Entry {
    const fn flag(mut self, f: u16) -> Entry {
        self.flags |= f;
        self
    }

    const fn kind(mut self, k: Kind) -> Entry {
        self.kind = k;
        self
    }

    pub const fn has_modrm(&self) -> bool {
        if self.flags & MODRM != 0 || matches!(self.kind, Kind::Group(_) | Kind::X87 | Kind::ReservedNop) {
            return true;
        }
        let mut i = 0;
        while i < self.ops.len() {
            use Op::*;
            if !matches!(
                self.ops[i],
                Ib | Iw | Iv | Iz | Jb | Jz | Ap | Ob | Ov | AL | CL | DX | RAX | EAX | Fv | One
                    | Xb | Xv | Xz | Yb | Yv | Yz | RegB(_) | RegV(_)
            ) {
                return true;
            }
            i += 1;
        }
        false
    }
}

pub const INVALID: Entry = Entry { name: "", ops: &[], kind: Kind::Invalid, flags: 0 };

macro_rules! e {
    ($name:expr $(, $op:expr)*) => {
        Entry { name: $name, ops: { use Op::*; &[$($op),*] }, kind: Kind::Insn, flags: 0 }
    };
}

macro_rules! grp {
    ($n:expr, $name:expr $(, $op:expr)*) => {
        e!($name $(, $op)*).kind(Kind::Group($n))
    };
}

macro_rules! pfx {
    ($name:expr) => {
        e!($name).kind(Kind::Prefix)
    };
}

/// Write `opcode => entry` pairs into one 256-entry table.
macro_rules! set {
    ($t:expr; $($i:expr => $e:expr),* $(,)?) => {
        $( $t[$i] = $e; )*
    };
}

const JCC: [&str; 16] = [
    "JO", "JNO", "JB", "JNB", "JZ", "JNZ", "JBE", "JNBE",
    "JS", "JNS", "JP", "JNP", "JL", "JNL", "JLE", "JNLE",
];
const SETCC: [&str; 16] = [
    "SETO", "SETNO", "SETB", "SETNB", "SETZ", "SETNZ", "SETBE", "SETNBE",
    "SETS", "SETNS", "SETP", "SETNP", "SETL", "SETNL", "SETLE", "SETNLE",
];
const CMOVCC: [&str; 16] = [
    "CMOVO", "CMOVNO", "CMOVB", "CMOVNB", "CMOVZ", "CMOVNZ", "CMOVBE", "CMOVNBE",
    "CMOVS", "CMOVNS", "CMOVP", "CMOVNP", "CMOVL", "CMOVNL", "CMOVLE", "CMOVNLE",
];

macro_rules! per_reg {
    ($($pre:ident)?, $v:ident $(, $post:ident)?) => {
        per_reg!(@ [0 1 2 3 4 5 6 7] ($($pre)?) $v ($($post)?))
    };
    (@ [$($n:literal)*] $pre:tt $v:ident $post:tt) => {
        [$( per_reg!(@one $n $pre $v $post) ),*]
    };
    (@one $n:literal () $v:ident ()) => { &[Op::$v($n)] };
    (@one $n:literal () $v:ident ($b:ident)) => { &[Op::$v($n), Op::$b] };
}

const REG_V: [&[Op]; 8] = per_reg!(, RegV);
const REG_V_RAX: [&[Op]; 8] = per_reg!(, RegV, RAX);
const REG_B_IB: [&[Op]; 8] = per_reg!(, RegB, Ib);
const REG_V_IV: [&[Op]; 8] = per_reg!(, RegV, Iv);

const fn with_ops(name: &'static str, ops: &'static [Op]) -> Entry {
    Entry { name, ops, kind: Kind::Insn, flags: 0 }
}

// ───────────────────────────── One-byte map ─────────────────────────────

const fn one_byte_32() -> [Entry; 256] {
    let mut t = [INVALID; 256];

    // 00..3F: the eight ALU rows
    let alu = ["ADD", "OR", "ADC", "SBB", "AND", "SUB", "XOR", "CMP"];
    let mut i = 0;
    while i < 8 {
        let b = i * 8;
        let n = alu[i];
        set!(t;
            b     => e!(n, Eb, Gb),
            b + 1 => e!(n, Ev, Gv),
            b + 2 => e!(n, Gb, Eb),
            b + 3 => e!(n, Gv, Ev),
            b + 4 => e!(n, AL, Ib),
            b + 5 => e!(n, RAX, Iz),
        );
        i += 1;
    }
    set!(t;
        0x06 => e!("PUSH ES").flag(I64),
        0x07 => e!("POP ES").flag(I64),
        0x0E => e!("PUSH CS").flag(I64),
        0x0F => e!("2BYTE").kind(Kind::Escape),
        0x16 => e!("PUSH SS").flag(I64),
        0x17 => e!("POP SS").flag(I64),
        0x1E => e!("PUSH DS").flag(I64),
        0x1F => e!("POP DS").flag(I64),
        0x26 => pfx!("ES"),
        0x27 => e!("DAA").flag(I64),
        0x2E => pfx!("CS"),
        0x2F => e!("DAS").flag(I64),
        0x36 => pfx!("SS"),
        0x37 => e!("AAA").flag(I64),
        0x3E => pfx!("DS"),
        0x3F => e!("AAS").flag(I64),
    );

    // 40..5F, 70..7F, B0..BF: register and condition-code rows
    let mut r = 0;
    while r < 8 {
        t[0x40 + r] = with_ops("INC", REG_V[r]).flag(I64);
        t[0x48 + r] = with_ops("DEC", REG_V[r]).flag(I64);
        t[0x50 + r] = with_ops("PUSH", REG_V[r]).flag(D64);
        t[0x58 + r] = with_ops("POP", REG_V[r]).flag(D64);
        t[0x90 + r] = with_ops("XCHG", REG_V_RAX[r]);
        t[0xB0 + r] = with_ops("MOV", REG_B_IB[r]);
        t[0xB8 + r] = with_ops("MOV", REG_V_IV[r]);
        t[0xD8 + r] = e!("ESC").kind(Kind::X87);
        r += 1;
    }
    let mut c = 0;
    while c < 16 {
        t[0x70 + c] = e!(JCC[c], Jb).flag(F64);
        c += 1;
    }

    set!(t;
        0x60 => e!("PUSHA").flag(I64),
        0x61 => e!("POPA").flag(I64),
        0x62 => e!("BOUND", Gv, Ma).flag(I64),
        0x63 => e!("ARPL", Ew, Gw).flag(I64),
        0x64 => pfx!("FS"),
        0x65 => pfx!("GS"),
        0x66 => pfx!("OPSIZE"),
        0x67 => pfx!("ADDRSIZE"),
        0x68 => e!("PUSH", Iz).flag(D64),
        0x69 => e!("IMUL", Gv, Ev, Iz),
        0x6A => e!("PUSH", Ib).flag(D64),
        0x6B => e!("IMUL", Gv, Ev, Ib),
        0x6C => e!("INSB", Yb, DX),
        0x6D => e!("INS", Yz, DX),
        0x6E => e!("OUTSB", DX, Xb),
        0x6F => e!("OUTS", DX, Xz),

        0x80 => grp!(1, "GRP1", Eb, Ib),
        0x81 => grp!(1, "GRP1", Ev, Iz),
        0x82 => grp!(1, "GRP1", Eb, Ib).flag(I64),
        0x83 => grp!(1, "GRP1", Ev, Ib),
        0x84 => e!("TEST", Eb, Gb),
        0x85 => e!("TEST", Ev, Gv),
        0x86 => e!("XCHG", Eb, Gb),
        0x87 => e!("XCHG", Ev, Gv),
        0x88 => e!("MOV", Eb, Gb),
        0x89 => e!("MOV", Ev, Gv),
        0x8A => e!("MOV", Gb, Eb),
        0x8B => e!("MOV", Gv, Ev),
        0x8C => e!("MOV", Ev, Sw),
        0x8D => e!("LEA", Gv, M),
        0x8E => e!("MOV", Sw, Ew),
        0x8F => grp!(GRP_1A, "POP", Ev).flag(D64),

        // 90 is NOP; XCHG r8,rAX with REX.B; PAUSE with F3
        0x90 => e!("NOP"),
        0x98 => e!("CBW/CWDE/CDQE"),
        0x99 => e!("CWD/CDQ/CQO"),
        0x9A => e!("CALLF", Ap).flag(I64),
        0x9B => e!("FWAIT"),
        0x9C => e!("PUSHF", Fv).flag(D64),
        0x9D => e!("POPF", Fv).flag(D64),
        0x9E => e!("SAHF"),
        0x9F => e!("LAHF"),

        0xA0 => e!("MOV", AL, Ob),
        0xA1 => e!("MOV", RAX, Ov),
        0xA2 => e!("MOV", Ob, AL),
        0xA3 => e!("MOV", Ov, RAX),
        0xA4 => e!("MOVSB", Yb, Xb),
        0xA5 => e!("MOVS", Yv, Xv),
        0xA6 => e!("CMPSB", Xb, Yb),
        0xA7 => e!("CMPS", Xv, Yv),
        0xA8 => e!("TEST", AL, Ib),
        0xA9 => e!("TEST", RAX, Iz),
        0xAA => e!("STOSB", Yb, AL),
        0xAB => e!("STOS", Yv, RAX),
        0xAC => e!("LODSB", AL, Xb),
        0xAD => e!("LODS", RAX, Xv),
        0xAE => e!("SCASB", AL, Yb),
        0xAF => e!("SCAS", RAX, Yv),

        0xC0 => grp!(2, "GRP2", Eb, Ib),
        0xC1 => grp!(2, "GRP2", Ev, Ib),
        0xC2 => e!("RET", Iw).flag(F64),
        0xC3 => e!("RET").flag(F64),
        0xC4 => e!("LES", Gz, Mp).flag(I64),
        0xC5 => e!("LDS", Gz, Mp).flag(I64),
        0xC6 => grp!(11, "MOV", Eb, Ib),
        0xC7 => grp!(11, "MOV", Ev, Iz),
        0xC8 => e!("ENTER", Iw, Ib),
        0xC9 => e!("LEAVE").flag(D64),
        0xCA => e!("RETF", Iw),
        0xCB => e!("RETF"),
        0xCC => e!("INT3"),
        0xCD => e!("INT", Ib),
        0xCE => e!("INTO").flag(I64),
        0xCF => e!("IRET"),

        0xD0 => grp!(2, "GRP2", Eb, One),
        0xD1 => grp!(2, "GRP2", Ev, One),
        0xD2 => grp!(2, "GRP2", Eb, CL),
        0xD3 => grp!(2, "GRP2", Ev, CL),
        0xD4 => e!("AAM", Ib).flag(I64),
        0xD5 => e!("AAD", Ib).flag(I64),
        0xD6 => e!("SALC").flag(I64),
        0xD7 => e!("XLAT"),

        0xE0 => e!("LOOPNE", Jb).flag(F64),
        0xE1 => e!("LOOPE", Jb).flag(F64),
        0xE2 => e!("LOOP", Jb).flag(F64),
        0xE3 => e!("JrCXZ", Jb).flag(F64),
        0xE4 => e!("IN", AL, Ib),
        0xE5 => e!("IN", EAX, Ib),
        0xE6 => e!("OUT", Ib, AL),
        0xE7 => e!("OUT", Ib, EAX),
        0xE8 => e!("CALL", Jz).flag(F64),
        0xE9 => e!("JMP", Jz).flag(F64),
        0xEA => e!("JMPF", Ap).flag(I64),
        0xEB => e!("JMP", Jb).flag(F64),
        0xEC => e!("IN", AL, DX),
        0xED => e!("IN", EAX, DX),
        0xEE => e!("OUT", DX, AL),
        0xEF => e!("OUT", DX, EAX),

        0xF0 => pfx!("LOCK"),
        0xF1 => e!("INT1"),
        0xF2 => pfx!("REPNE"),
        0xF3 => pfx!("REP"),
        0xF4 => e!("HLT"),
        0xF5 => e!("CMC"),
        // Grp3 /0 and /1 (TEST) also take Ib (F6) or Iz (F7)
        0xF6 => grp!(3, "GRP3", Eb),
        0xF7 => grp!(3, "GRP3", Ev),
        0xF8 => e!("CLC"),
        0xF9 => e!("STC"),
        0xFA => e!("CLI"),
        0xFB => e!("STI"),
        0xFC => e!("CLD"),
        0xFD => e!("STD"),
        0xFE => grp!(4, "GRP4"),
        0xFF => grp!(5, "GRP5"),
    );
    t
}

const fn one_byte_64() -> [Entry; 256] {
    let mut t = one_byte_32();
    let mut i = 0;
    while i < 256 {
        if t[i].flags & I64 != 0 {
            t[i] = INVALID;
        }
        i += 1;
    }
    let mut r = 0x40;
    while r < 0x50 {
        t[r] = pfx!("REX").flag(O64);
        r += 1;
    }
    set!(t;
        0x63 => e!("MOVSXD", Gv, Ev).flag(O64),
        0xC4 => pfx!("VEX3"),
        0xC5 => pfx!("VEX2"),
        0xD6 => e!("UDB").flag(O64),
    );
    t
}

// ───────────────────────────── 0F map ─────────────────────────────

const NP: usize = Pfx::None as usize;
const P66: usize = Pfx::P66 as usize;
const F3: usize = Pfx::PF3 as usize;
const F2: usize = Pfx::PF2 as usize;
const P66F2: usize = Pfx::P66F2 as usize;

pub type Map = [[Entry; 256]; 5];

/// MMX form in the no-prefix column, XMM/YMM form in the 66 column.
const fn mmx(t: &mut Map, op: usize, mm: &'static str, vx: &'static str) {
    t[NP][op] = e!(mm, Pq, Qq);
    t[P66][op] = e!(vx, Vx, Hx, Wx);
}

/// The regular ps / pd / ss / sd quartet.
const fn fp4(t: &mut Map, op: usize, n: [&'static str; 4]) {
    t[NP][op] = e!(n[0], Vps, Hps, Wps);
    t[P66][op] = e!(n[1], Vpd, Hpd, Wpd);
    t[F3][op] = e!(n[2], Vss, Hss, Wss);
    t[F2][op] = e!(n[3], Vsd, Hsd, Wsd);
}

const fn map_0f() -> Map {
    let mut t = [[INVALID; 256]; 5];

    let mut c = 0;
    while c < 16 {
        t[NP][0x40 + c] = e!(CMOVCC[c], Gv, Ev).flag(ANYPFX);
        t[NP][0x80 + c] = e!(JCC[c], Jz).flag(F64 | ANYPFX);
        t[NP][0x90 + c] = e!(SETCC[c], Eb).flag(ANYPFX);
        c += 1;
    }
    let mut r = 0;
    while r < 8 {
        t[NP][0xC8 + r] = with_ops("BSWAP", REG_V[r]).flag(ANYPFX);
        r += 1;
    }

    // Entries where 66/F2/F3 are ordinary prefixes
    set!(t[NP];
        0x00 => grp!(6, "GRP6").flag(ANYPFX),
        0x01 => grp!(7, "GRP7").flag(ANYPFX),
        0x02 => e!("LAR", Gv, Ew).flag(ANYPFX),
        0x03 => e!("LSL", Gv, Ew).flag(ANYPFX),
        0x05 => e!("SYSCALL").flag(O64 | ANYPFX),
        0x06 => e!("CLTS").flag(ANYPFX),
        0x07 => e!("SYSRET").flag(O64 | ANYPFX),
        0x08 => e!("INVD").flag(ANYPFX),
        0x09 => e!("WBINVD").flag(ANYPFX),
        0x0B => e!("UD2").flag(ANYPFX),
        0x0D => e!("PREFETCHW", Ev).flag(ANYPFX),
        0x18 => grp!(16, "PREFETCH").flag(ANYPFX),
        0x19 => e!("NOP").kind(Kind::ReservedNop).flag(ANYPFX),
        0x1C => grp!(18, "GRP18").flag(ANYPFX),
        0x1D => e!("NOP").kind(Kind::ReservedNop).flag(ANYPFX),
        0x1E => e!("NOP").kind(Kind::ReservedNop).flag(ANYPFX),
        0x1F => e!("NOP", Ev).flag(ANYPFX),
        0x20 => e!("MOV", Rd, Cd).flag(ANYPFX),
        0x21 => e!("MOV", Rd, Dd).flag(ANYPFX),
        0x22 => e!("MOV", Cd, Rd).flag(ANYPFX),
        0x23 => e!("MOV", Dd, Rd).flag(ANYPFX),
        0x30 => e!("WRMSR").flag(ANYPFX),
        0x31 => e!("RDTSC").flag(ANYPFX),
        0x32 => e!("RDMSR").flag(ANYPFX),
        0x33 => e!("RDPMC").flag(ANYPFX),
        0x34 => e!("SYSENTER").flag(ANYPFX),
        0x35 => e!("SYSEXIT").flag(ANYPFX),
        0x37 => e!("GETSEC").flag(ANYPFX),
        0x38 => e!("3BYTE_38").kind(Kind::Escape).flag(ANYPFX),
        0x3A => e!("3BYTE_3A").kind(Kind::Escape).flag(ANYPFX),
        0x71 => grp!(12, "GRP12").flag(ANYPFX),
        0x72 => grp!(13, "GRP13").flag(ANYPFX),
        0x73 => grp!(14, "GRP14").flag(ANYPFX),
        0xA0 => e!("PUSH FS").flag(D64 | ANYPFX),
        0xA1 => e!("POP FS").flag(D64 | ANYPFX),
        0xA2 => e!("CPUID").flag(ANYPFX),
        0xA3 => e!("BT", Ev, Gv).flag(ANYPFX),
        0xA4 => e!("SHLD", Ev, Gv, Ib).flag(ANYPFX),
        0xA5 => e!("SHLD", Ev, Gv, CL).flag(ANYPFX),
        0xA8 => e!("PUSH GS").flag(D64 | ANYPFX),
        0xA9 => e!("POP GS").flag(D64 | ANYPFX),
        0xAA => e!("RSM").flag(ANYPFX),
        0xAB => e!("BTS", Ev, Gv).flag(ANYPFX),
        0xAC => e!("SHRD", Ev, Gv, Ib).flag(ANYPFX),
        0xAD => e!("SHRD", Ev, Gv, CL).flag(ANYPFX),
        0xAE => grp!(15, "GRP15").flag(ANYPFX),
        0xAF => e!("IMUL", Gv, Ev).flag(ANYPFX),
        0xB0 => e!("CMPXCHG", Eb, Gb).flag(ANYPFX),
        0xB1 => e!("CMPXCHG", Ev, Gv).flag(ANYPFX),
        0xB2 => e!("LSS", Gv, Mp).flag(ANYPFX),
        0xB3 => e!("BTR", Ev, Gv).flag(ANYPFX),
        0xB4 => e!("LFS", Gv, Mp).flag(ANYPFX),
        0xB5 => e!("LGS", Gv, Mp).flag(ANYPFX),
        0xB6 => e!("MOVZX", Gv, Eb).flag(ANYPFX),
        0xB7 => e!("MOVZX", Gv, Ew).flag(ANYPFX),
        0xB8 => e!("JMPE"), // reserved for the IPF emulator
        0xB9 => grp!(10, "UD1").flag(ANYPFX),
        0xBA => grp!(8, "GRP8", Ev, Ib).flag(ANYPFX),
        0xBB => e!("BTC", Ev, Gv).flag(ANYPFX),
        0xBC => e!("BSF", Gv, Ev).flag(ANYPFX),
        0xBD => e!("BSR", Gv, Ev).flag(ANYPFX),
        0xBE => e!("MOVSX", Gv, Eb).flag(ANYPFX),
        0xBF => e!("MOVSX", Gv, Ew).flag(ANYPFX),
        0xC0 => e!("XADD", Eb, Gb).flag(ANYPFX),
        0xC1 => e!("XADD", Ev, Gv).flag(ANYPFX),
        0xC7 => grp!(9, "GRP9").flag(ANYPFX),
        0xFF => e!("UD0").flag(MODRM | ANYPFX),
    );

    t[F3][0x09] = e!("WBNOINVD");
    t[F3][0xB8] = e!("POPCNT", Gv, Ev);
    t[F3][0xBC] = e!("TZCNT", Gv, Ev);
    t[F3][0xBD] = e!("LZCNT", Gv, Ev);

    // MPX (operands are not listed in the map)
    t[NP][0x1A] = e!("BNDLDX").flag(MODRM);
    t[P66][0x1A] = e!("BNDMOV").flag(MODRM);
    t[F3][0x1A] = e!("BNDCL").flag(MODRM);
    t[F2][0x1A] = e!("BNDCU").flag(MODRM);
    t[NP][0x1B] = e!("BNDSTX").flag(MODRM);
    t[P66][0x1B] = e!("BNDMOV").flag(MODRM);
    t[F3][0x1B] = e!("BNDMK").flag(MODRM);
    t[F2][0x1B] = e!("BNDCN").flag(MODRM);

    // 10..17
    set!(t[NP];
        0x10 => e!("vmovups", Vps, Wps),
        0x11 => e!("vmovups", Wps, Vps),
        0x12 => e!("vmovlps/vmovhlps", Vq, Hq, Mq_Uq), // memory/register form
        0x13 => e!("vmovlps", Mq, Vq),
        0x14 => e!("vunpcklps", Vx, Hx, Wx),
        0x15 => e!("vunpckhps", Vx, Hx, Wx),
        0x16 => e!("vmovhps/vmovlhps", Vdq, Hq, Mq_Uq).flag(V1),
        0x17 => e!("vmovhps", Mq, Vq).flag(V1),
    );
    set!(t[P66];
        0x10 => e!("vmovupd", Vpd, Wpd),
        0x11 => e!("vmovupd", Wpd, Vpd),
        0x12 => e!("vmovlpd", Vq, Hq, Mq),
        0x13 => e!("vmovlpd", Mq, Vq),
        0x14 => e!("vunpcklpd", Vx, Hx, Wx),
        0x15 => e!("vunpckhpd", Vx, Hx, Wx),
        0x16 => e!("vmovhpd", Vdq, Hq, Mq).flag(V1),
        0x17 => e!("vmovhpd", Mq, Vq).flag(V1),
    );
    set!(t[F3];
        0x10 => e!("vmovss", Vx, Hx, Wss),
        0x11 => e!("vmovss", Wss, Hx, Vss),
        0x12 => e!("vmovsldup", Vx, Wx),
        0x16 => e!("vmovshdup", Vx, Wx),
    );
    set!(t[F2];
        0x10 => e!("vmovsd", Vx, Hx, Wsd),
        0x11 => e!("vmovsd", Wsd, Hx, Vsd),
        0x12 => e!("vmovddup", Vx, Wx),
    );

    // 28..2F
    set!(t[NP];
        0x28 => e!("vmovaps", Vps, Wps),
        0x29 => e!("vmovaps", Wps, Vps),
        0x2A => e!("cvtpi2ps", Vps, Qpi),
        0x2B => e!("vmovntps", Mps, Vps),
        0x2C => e!("cvttps2pi", Ppi, Wps),
        0x2D => e!("cvtps2pi", Ppi, Wps),
        0x2E => e!("vucomiss", Vss, Wss),
        0x2F => e!("vcomiss", Vss, Wss),
    );
    set!(t[P66];
        0x28 => e!("vmovapd", Vpd, Wpd),
        0x29 => e!("vmovapd", Wpd, Vpd),
        0x2A => e!("cvtpi2pd", Vpd, Qpi),
        0x2B => e!("vmovntpd", Mpd, Vpd),
        0x2C => e!("cvttpd2pi", Ppi, Wpd),
        0x2D => e!("cvtpd2pi", Ppi, Wpd),
        0x2E => e!("vucomisd", Vsd, Wsd),
        0x2F => e!("vcomisd", Vsd, Wsd),
    );
    set!(t[F3];
        0x2A => e!("vcvtsi2ss", Vss, Hss, Ey),
        0x2C => e!("vcvttss2si", Gy, Wss),
        0x2D => e!("vcvtss2si", Gy, Wss),
    );
    set!(t[F2];
        0x2A => e!("vcvtsi2sd", Vsd, Hsd, Ey),
        0x2C => e!("vcvttsd2si", Gy, Wsd),
        0x2D => e!("vcvtsd2si", Gy, Wsd),
    );

    // 50..5F
    set!(t[NP];
        0x50 => e!("vmovmskps", Gy, Ups),
        0x51 => e!("vsqrtps", Vps, Wps),
        0x52 => e!("vrsqrtps", Vps, Wps),
        0x53 => e!("vrcpps", Vps, Wps),
        0x54 => e!("vandps", Vps, Hps, Wps),
        0x55 => e!("vandnps", Vps, Hps, Wps),
        0x56 => e!("vorps", Vps, Hps, Wps),
        0x57 => e!("vxorps", Vps, Hps, Wps),
        0x5A => e!("vcvtps2pd", Vpd, Wps),
        0x5B => e!("vcvtdq2ps", Vps, Wdq),
    );
    set!(t[P66];
        0x50 => e!("vmovmskpd", Gy, Upd),
        0x51 => e!("vsqrtpd", Vpd, Wpd),
        0x54 => e!("vandpd", Vpd, Hpd, Wpd),
        0x55 => e!("vandnpd", Vpd, Hpd, Wpd),
        0x56 => e!("vorpd", Vpd, Hpd, Wpd),
        0x57 => e!("vxorpd", Vpd, Hpd, Wpd),
        0x5A => e!("vcvtpd2ps", Vps, Wpd),
        0x5B => e!("vcvtps2dq", Vdq, Wps),
    );
    set!(t[F3];
        0x51 => e!("vsqrtss", Vss, Hss, Wss),
        0x52 => e!("vrsqrtss", Vss, Hss, Wss),
        0x53 => e!("vrcpss", Vss, Hss, Wss),
        0x5A => e!("vcvtss2sd", Vsd, Hx, Wss),
        0x5B => e!("vcvttps2dq", Vdq, Wps),
    );
    set!(t[F2];
        0x51 => e!("vsqrtsd", Vsd, Hsd, Wsd),
        0x5A => e!("vcvtsd2ss", Vss, Hx, Wsd),
    );
    fp4(&mut t, 0x58, ["vaddps", "vaddpd", "vaddss", "vaddsd"]);
    fp4(&mut t, 0x59, ["vmulps", "vmulpd", "vmulss", "vmulsd"]);
    fp4(&mut t, 0x5C, ["vsubps", "vsubpd", "vsubss", "vsubsd"]);
    fp4(&mut t, 0x5D, ["vminps", "vminpd", "vminss", "vminsd"]);
    fp4(&mut t, 0x5E, ["vdivps", "vdivpd", "vdivss", "vdivsd"]);
    fp4(&mut t, 0x5F, ["vmaxps", "vmaxpd", "vmaxss", "vmaxsd"]);

    // 60..6F
    mmx(&mut t, 0x60, "punpcklbw", "vpunpcklbw");
    mmx(&mut t, 0x61, "punpcklwd", "vpunpcklwd");
    mmx(&mut t, 0x62, "punpckldq", "vpunpckldq");
    mmx(&mut t, 0x63, "packsswb", "vpacksswb");
    mmx(&mut t, 0x64, "pcmpgtb", "vpcmpgtb");
    mmx(&mut t, 0x65, "pcmpgtw", "vpcmpgtw");
    mmx(&mut t, 0x66, "pcmpgtd", "vpcmpgtd");
    mmx(&mut t, 0x67, "packuswb", "vpackuswb");
    mmx(&mut t, 0x68, "punpckhbw", "vpunpckhbw");
    mmx(&mut t, 0x69, "punpckhwd", "vpunpckhwd");
    mmx(&mut t, 0x6A, "punpckhdq", "vpunpckhdq");
    mmx(&mut t, 0x6B, "packssdw", "vpackssdw");
    // MMX unpacks read a doubleword source
    set!(t[NP];
        0x60 => e!("punpcklbw", Pq, Qd),
        0x61 => e!("punpcklwd", Pq, Qd),
        0x62 => e!("punpckldq", Pq, Qd),
        0x68 => e!("punpckhbw", Pq, Qd),
        0x69 => e!("punpckhwd", Pq, Qd),
        0x6A => e!("punpckhdq", Pq, Qd),
        0x6B => e!("packssdw", Pq, Qd),
        0x6E => e!("movd/q", Pd, Ey),
        0x6F => e!("movq", Pq, Qq),
    );
    set!(t[P66];
        0x6C => e!("vpunpcklqdq", Vx, Hx, Wx),
        0x6D => e!("vpunpckhqdq", Vx, Hx, Wx),
        0x6E => e!("vmovd/q", Vy, Ey),
        0x6F => e!("vmovdqa", Vx, Wx),
    );
    t[F3][0x6F] = e!("vmovdqu", Vx, Wx);

    // 70..7F
    set!(t[NP];
        0x70 => e!("pshufw", Pq, Qq, Ib),
        // without VEX: EMMS; VEX.L=0: vzeroupper; VEX.L=1: vzeroall
        0x77 => e!("emms/vzeroupper/vzeroall"),
        0x78 => e!("VMREAD", Ey, Gy),
        0x79 => e!("VMWRITE", Gy, Ey),
        0x7E => e!("movd/q", Ey, Pd),
        0x7F => e!("movq", Qq, Pq),
    );
    t[P66][0x70] = e!("vpshufd", Vx, Wx, Ib);
    t[F3][0x70] = e!("vpshufhw", Vx, Wx, Ib);
    t[F2][0x70] = e!("vpshuflw", Vx, Wx, Ib);
    mmx(&mut t, 0x74, "pcmpeqb", "vpcmpeqb");
    mmx(&mut t, 0x75, "pcmpeqw", "vpcmpeqw");
    mmx(&mut t, 0x76, "pcmpeqd", "vpcmpeqd");
    set!(t[P66];
        0x7C => e!("vhaddpd", Vpd, Hpd, Wpd),
        0x7D => e!("vhsubpd", Vpd, Hpd, Wpd),
        0x7E => e!("vmovd/q", Ey, Vy),
        0x7F => e!("vmovdqa", Wx, Vx),
    );
    t[F3][0x7E] = e!("vmovq", Vq, Wq);
    t[F3][0x7F] = e!("vmovdqu", Wx, Vx);
    t[F2][0x7C] = e!("vhaddps", Vps, Hps, Wps);
    t[F2][0x7D] = e!("vhsubps", Vps, Hps, Wps);

    // C2..C6
    set!(t[NP];
        0xC2 => e!("vcmpps", Vps, Hps, Wps, Ib),
        0xC3 => e!("movnti", My, Gy),
        0xC4 => e!("pinsrw", Pq, Ry_Mw, Ib),
        0xC5 => e!("pextrw", Gd, Nq, Ib),
        0xC6 => e!("vshufps", Vps, Hps, Wps, Ib),
    );
    set!(t[P66];
        0xC2 => e!("vcmppd", Vpd, Hpd, Wpd, Ib),
        0xC4 => e!("vpinsrw", Vdq, Hdq, Ry_Mw, Ib),
        0xC5 => e!("vpextrw", Gd, Udq, Ib),
        0xC6 => e!("vshufpd", Vpd, Hpd, Wpd, Ib),
    );
    t[F3][0xC2] = e!("vcmpss", Vss, Hss, Wss, Ib);
    t[F2][0xC2] = e!("vcmpsd", Vsd, Hsd, Wsd, Ib);

    // D0..FE
    mmx(&mut t, 0xD1, "psrlw", "vpsrlw");
    mmx(&mut t, 0xD2, "psrld", "vpsrld");
    mmx(&mut t, 0xD3, "psrlq", "vpsrlq");
    mmx(&mut t, 0xD4, "paddq", "vpaddq");
    mmx(&mut t, 0xD5, "pmullw", "vpmullw");
    mmx(&mut t, 0xD8, "psubusb", "vpsubusb");
    mmx(&mut t, 0xD9, "psubusw", "vpsubusw");
    mmx(&mut t, 0xDA, "pminub", "vpminub");
    mmx(&mut t, 0xDB, "pand", "vpand");
    mmx(&mut t, 0xDC, "paddusb", "vpaddusb");
    mmx(&mut t, 0xDD, "paddusw", "vpaddusw");
    mmx(&mut t, 0xDE, "pmaxub", "vpmaxub");
    mmx(&mut t, 0xDF, "pandn", "vpandn");
    mmx(&mut t, 0xE0, "pavgb", "vpavgb");
    mmx(&mut t, 0xE1, "psraw", "vpsraw");
    mmx(&mut t, 0xE2, "psrad", "vpsrad");
    mmx(&mut t, 0xE3, "pavgw", "vpavgw");
    mmx(&mut t, 0xE4, "pmulhuw", "vpmulhuw");
    mmx(&mut t, 0xE5, "pmulhw", "vpmulhw");
    mmx(&mut t, 0xE8, "psubsb", "vpsubsb");
    mmx(&mut t, 0xE9, "psubsw", "vpsubsw");
    mmx(&mut t, 0xEA, "pminsw", "vpminsw");
    mmx(&mut t, 0xEB, "por", "vpor");
    mmx(&mut t, 0xEC, "paddsb", "vpaddsb");
    mmx(&mut t, 0xED, "paddsw", "vpaddsw");
    mmx(&mut t, 0xEE, "pmaxsw", "vpmaxsw");
    mmx(&mut t, 0xEF, "pxor", "vpxor");
    mmx(&mut t, 0xF1, "psllw", "vpsllw");
    mmx(&mut t, 0xF2, "pslld", "vpslld");
    mmx(&mut t, 0xF3, "psllq", "vpsllq");
    mmx(&mut t, 0xF4, "pmuludq", "vpmuludq");
    mmx(&mut t, 0xF5, "pmaddwd", "vpmaddwd");
    mmx(&mut t, 0xF6, "psadbw", "vpsadbw");
    mmx(&mut t, 0xF8, "psubb", "vpsubb");
    mmx(&mut t, 0xF9, "psubw", "vpsubw");
    mmx(&mut t, 0xFA, "psubd", "vpsubd");
    mmx(&mut t, 0xFB, "psubq", "vpsubq");
    mmx(&mut t, 0xFC, "paddb", "vpaddb");
    mmx(&mut t, 0xFD, "paddw", "vpaddw");
    mmx(&mut t, 0xFE, "paddd", "vpaddd");

    set!(t[NP];
        0xD7 => e!("pmovmskb", Gd, Nq),
        0xE7 => e!("movntq", Mq, Pq),
        0xF7 => e!("maskmovq", Pq, Nq),
    );
    set!(t[P66];
        0xD0 => e!("vaddsubpd", Vpd, Hpd, Wpd),
        0xD6 => e!("vmovq", Wq, Vq),
        0xD7 => e!("vpmovmskb", Gd, Ux),
        0xE6 => e!("vcvttpd2dq", Vx, Wpd),
        0xE7 => e!("vmovntdq", Mx, Vx),
        0xF7 => e!("vmaskmovdqu", Vdq, Udq),
    );
    t[F3][0xD6] = e!("movq2dq", Vdq, Nq);
    t[F3][0xE6] = e!("vcvtdq2pd", Vx, Wdq);
    set!(t[F2];
        0xD0 => e!("vaddsubps", Vps, Hps, Wps),
        0xD6 => e!("movdq2q", Pq, Uq),
        0xE6 => e!("vcvtpd2dq", Vx, Wpd),
        0xF0 => e!("vlddqu", Vx, Mx),
    );
    t
}

// ───────────────────────────── 0F 38 map ─────────────────────────────

const fn map_0f38() -> Map {
    let mut t = [[INVALID; 256]; 5];

    mmx(&mut t, 0x00, "pshufb", "vpshufb");
    mmx(&mut t, 0x01, "phaddw", "vphaddw");
    mmx(&mut t, 0x02, "phaddd", "vphaddd");
    mmx(&mut t, 0x03, "phaddsw", "vphaddsw");
    mmx(&mut t, 0x04, "pmaddubsw", "vpmaddubsw");
    mmx(&mut t, 0x05, "phsubw", "vphsubw");
    mmx(&mut t, 0x06, "phsubd", "vphsubd");
    mmx(&mut t, 0x07, "phsubsw", "vphsubsw");
    mmx(&mut t, 0x08, "psignb", "vpsignb");
    mmx(&mut t, 0x09, "psignw", "vpsignw");
    mmx(&mut t, 0x0A, "psignd", "vpsignd");
    mmx(&mut t, 0x0B, "pmulhrsw", "vpmulhrsw");

    set!(t[NP];
        0x1C => e!("pabsb", Pq, Qq),
        0x1D => e!("pabsw", Pq, Qq),
        0x1E => e!("pabsd", Pq, Qq),
        0xC8 => e!("sha1nexte", Vdq, Wdq),
        0xC9 => e!("sha1msg1", Vdq, Wdq),
        0xCA => e!("sha1msg2", Vdq, Wdq),
        0xCB => e!("sha256rnds2", Vdq, Wdq),
        0xCC => e!("sha256msg1", Vdq, Wdq),
        0xCD => e!("sha256msg2", Vdq, Wdq),
        0xF0 => e!("MOVBE", Gy, My),
        0xF1 => e!("MOVBE", My, Gy),
        0xF2 => e!("ANDN", Gy, By, Ey).flag(VEX),
        0xF3 => grp!(17, "GRP17").flag(VEX),
        0xF5 => e!("BZHI", Gy, Ey, By).flag(VEX),
        0xF7 => e!("BEXTR", Gy, Ey, By).flag(VEX),
    );

    set!(t[P66];
        0x0C => e!("vpermilps", Vx, Hx, Wx).flag(VEX),
        0x0D => e!("vpermilpd", Vx, Hx, Wx).flag(VEX),
        0x0E => e!("vtestps", Vx, Wx).flag(VEX),
        0x0F => e!("vtestpd", Vx, Wx).flag(VEX),
        0x10 => e!("pblendvb", Vdq, Wdq),
        0x13 => e!("vcvtph2ps", Vx, Wx).flag(VEX),
        0x14 => e!("blendvps", Vdq, Wdq),
        0x15 => e!("blendvpd", Vdq, Wdq),
        0x16 => e!("vpermps", Vqq, Hqq, Wqq).flag(VEX),
        0x17 => e!("vptest", Vx, Wx),
        0x18 => e!("vbroadcastss", Vx, Wd).flag(VEX),
        0x19 => e!("vbroadcastsd", Vqq, Wq).flag(VEX),
        0x1A => e!("vbroadcastf128", Vqq, Mdq).flag(VEX),
        0x1C => e!("vpabsb", Vx, Wx),
        0x1D => e!("vpabsw", Vx, Wx),
        0x1E => e!("vpabsd", Vx, Wx),
        0x20 => e!("vpmovsxbw", Vx, Ux_Mq),
        0x21 => e!("vpmovsxbd", Vx, Ux_Md),
        0x22 => e!("vpmovsxbq", Vx, Ux_Mw),
        0x23 => e!("vpmovsxwd", Vx, Ux_Mq),
        0x24 => e!("vpmovsxwq", Vx, Ux_Md),
        0x25 => e!("vpmovsxdq", Vx, Ux_Mq),
        0x28 => e!("vpmuldq", Vx, Hx, Wx),
        0x29 => e!("vpcmpeqq", Vx, Hx, Wx),
        0x2A => e!("vmovntdqa", Vx, Mx),
        0x2B => e!("vpackusdw", Vx, Hx, Wx),
        0x2C => e!("vmaskmovps", Vx, Hx, Mx).flag(VEX),
        0x2D => e!("vmaskmovpd", Vx, Hx, Mx).flag(VEX),
        0x2E => e!("vmaskmovps", Mx, Hx, Vx).flag(VEX),
        0x2F => e!("vmaskmovpd", Mx, Hx, Vx).flag(VEX),
        0x30 => e!("vpmovzxbw", Vx, Ux_Mq),
        0x31 => e!("vpmovzxbd", Vx, Ux_Md),
        0x32 => e!("vpmovzxbq", Vx, Ux_Mw),
        0x33 => e!("vpmovzxwd", Vx, Ux_Mq),
        0x34 => e!("vpmovzxwq", Vx, Ux_Md),
        0x35 => e!("vpmovzxdq", Vx, Ux_Mq),
        0x36 => e!("vpermd", Vqq, Hqq, Wqq).flag(VEX),
        0x37 => e!("vpcmpgtq", Vx, Hx, Wx),
        0x38 => e!("vpminsb", Vx, Hx, Wx),
        0x39 => e!("vpminsd", Vx, Hx, Wx),
        0x3A => e!("vpminuw", Vx, Hx, Wx),
        0x3B => e!("vpminud", Vx, Hx, Wx),
        0x3C => e!("vpmaxsb", Vx, Hx, Wx),
        0x3D => e!("vpmaxsd", Vx, Hx, Wx),
        0x3E => e!("vpmaxuw", Vx, Hx, Wx),
        0x3F => e!("vpmaxud", Vx, Hx, Wx),
        0x40 => e!("vpmulld", Vx, Hx, Wx),
        0x41 => e!("vphminposuw", Vdq, Wdq),
        0x45 => e!("vpsrlvd/q", Vx, Hx, Wx).flag(VEX),
        0x46 => e!("vpsravd", Vx, Hx, Wx).flag(VEX),
        0x47 => e!("vpsllvd/q", Vx, Hx, Wx).flag(VEX),
        0x58 => e!("vpbroadcastd", Vx, Wx).flag(VEX),
        0x59 => e!("vpbroadcastq", Vx, Wx).flag(VEX),
        0x5A => e!("vbroadcasti128", Vqq, Mdq).flag(VEX),
        0x78 => e!("vpbroadcastb", Vx, Wx).flag(VEX),
        0x79 => e!("vpbroadcastw", Vx, Wx).flag(VEX),
        0x80 => e!("INVEPT", Gy, Mdq),
        0x81 => e!("INVVPID", Gy, Mdq),
        0x82 => e!("INVPCID", Gy, Mdq),
        0x8C => e!("vpmaskmovd/q", Vx, Hx, Mx).flag(VEX),
        0x8E => e!("vpmaskmovd/q", Mx, Vx, Hx).flag(VEX),
        0xDB => e!("vaesimc", Vdq, Wdq),
        0xDC => e!("vaesenc", Vdq, Hdq, Wdq),
        0xDD => e!("vaesenclast", Vdq, Hdq, Wdq),
        0xDE => e!("vaesdec", Vdq, Hdq, Wdq),
        0xDF => e!("vaesdeclast", Vdq, Hdq, Wdq),
        0xF0 => e!("MOVBE", Gw, Mw),
        0xF1 => e!("MOVBE", Mw, Gw),
        0xF6 => e!("ADCX", Gy, Ey),
        0xF7 => e!("SHLX", Gy, Ey, By).flag(VEX),
    );

    // Gathers and FMA (all VEX only), rows 9, A and B
    let fma: [(usize, &str); 34] = [
        (0x90, "vpgatherdd/q"), (0x91, "vpgatherqd/q"),
        (0x92, "vgatherdps/d"), (0x93, "vgatherqps/d"),
        (0x96, "vfmaddsub132ps/d"), (0x97, "vfmsubadd132ps/d"),
        (0x98, "vfmadd132ps/d"), (0x99, "vfmadd132ss/d"),
        (0x9A, "vfmsub132ps/d"), (0x9B, "vfmsub132ss/d"),
        (0x9C, "vfnmadd132ps/d"), (0x9D, "vfnmadd132ss/d"),
        (0x9E, "vfnmsub132ps/d"), (0x9F, "vfnmsub132ss/d"),
        (0xA6, "vfmaddsub213ps/d"), (0xA7, "vfmsubadd213ps/d"),
        (0xA8, "vfmadd213ps/d"), (0xA9, "vfmadd213ss/d"),
        (0xAA, "vfmsub213ps/d"), (0xAB, "vfmsub213ss/d"),
        (0xAC, "vfnmadd213ps/d"), (0xAD, "vfnmadd213ss/d"),
        (0xAE, "vfnmsub213ps/d"), (0xAF, "vfnmsub213ss/d"),
        (0xB6, "vfmaddsub231ps/d"), (0xB7, "vfmsubadd231ps/d"),
        (0xB8, "vfmadd231ps/d"), (0xB9, "vfmadd231ss/d"),
        (0xBA, "vfmsub231ps/d"), (0xBB, "vfmsub231ss/d"),
        (0xBC, "vfnmadd231ps/d"), (0xBD, "vfnmadd231ss/d"),
        (0xBE, "vfnmsub231ps/d"), (0xBF, "vfnmsub231ss/d"),
    ];
    let mut i = 0;
    while i < fma.len() {
        t[P66][fma[i].0] = e!(fma[i].1, Vx, Hx, Wx).flag(VEX);
        i += 1;
    }

    set!(t[F3];
        0xF5 => e!("PEXT", Gy, By, Ey).flag(VEX),
        0xF6 => e!("ADOX", Gy, Ey),
        0xF7 => e!("SARX", Gy, Ey, By).flag(VEX),
        0xF8 => e!("UWRMSR").flag(MODRM),
    );
    set!(t[F2];
        0xF0 => e!("CRC32", Gd, Eb),
        0xF1 => e!("CRC32", Gd, Ey),
        0xF5 => e!("PDEP", Gy, By, Ey).flag(VEX),
        0xF6 => e!("MULX", Gy, By, Ey).flag(VEX), // rDX is implicit
        0xF7 => e!("SHRX", Gy, Ey, By).flag(VEX),
        0xF8 => e!("URDMSR").flag(MODRM),
    );
    t[P66F2][0xF0] = e!("CRC32", Gd, Eb);
    t[P66F2][0xF1] = e!("CRC32", Gd, Ew);
    t
}

// ───────────────────────────── 0F 3A map ─────────────────────────────

const fn map_0f3a() -> Map {
    let mut t = [[INVALID; 256]; 5];

    t[NP][0x0F] = e!("palignr", Pq, Qq, Ib);
    t[NP][0xCC] = e!("sha1rnds4", Vdq, Wdq, Ib);
    t[F2][0xF0] = e!("RORX", Gy, Ey, Ib).flag(VEX);

    set!(t[P66];
        0x00 => e!("vpermq", Vqq, Wqq, Ib).flag(VEX),
        0x01 => e!("vpermpd", Vqq, Wqq, Ib).flag(VEX),
        0x02 => e!("vpblendd", Vx, Hx, Wx, Ib).flag(VEX),
        0x04 => e!("vpermilps", Vx, Wx, Ib).flag(VEX),
        0x05 => e!("vpermilpd", Vx, Wx, Ib).flag(VEX),
        0x06 => e!("vperm2f128", Vqq, Hqq, Wqq, Ib).flag(VEX),
        0x08 => e!("vroundps", Vx, Wx, Ib),
        0x09 => e!("vroundpd", Vx, Wx, Ib),
        0x0A => e!("vroundss", Vss, Wss, Ib),
        0x0B => e!("vroundsd", Vsd, Wsd, Ib),
        0x0C => e!("vblendps", Vx, Hx, Wx, Ib),
        0x0D => e!("vblendpd", Vx, Hx, Wx, Ib),
        0x0E => e!("vpblendw", Vx, Hx, Wx, Ib),
        0x0F => e!("vpalignr", Vx, Hx, Wx, Ib),
        0x14 => e!("vpextrb", Rd_Mb, Vdq, Ib),
        0x15 => e!("vpextrw", Rd_Mw, Vdq, Ib),
        0x16 => e!("vpextrd/q", Ey, Vdq, Ib),
        0x17 => e!("vextractps", Ed, Vdq, Ib),
        0x18 => e!("vinsertf128", Vqq, Hqq, Wqq, Ib).flag(VEX),
        0x19 => e!("vextractf128", Wdq, Vqq, Ib).flag(VEX),
        0x1D => e!("vcvtps2ph", Wx, Vx, Ib).flag(VEX),
        0x20 => e!("vpinsrb", Vdq, Hdq, Ry_Mb, Ib),
        0x21 => e!("vinsertps", Vdq, Hdq, Udq_Md, Ib),
        0x22 => e!("vpinsrd/q", Vdq, Hdq, Ey, Ib),
        0x38 => e!("vinserti128", Vqq, Hqq, Wqq, Ib).flag(VEX),
        0x39 => e!("vextracti128", Wdq, Vqq, Ib).flag(VEX),
        0x40 => e!("vdpps", Vx, Hx, Wx, Ib),
        0x41 => e!("vdppd", Vdq, Hdq, Wdq, Ib),
        0x42 => e!("vmpsadbw", Vx, Hx, Wx, Ib),
        0x44 => e!("vpclmulqdq", Vdq, Hdq, Wdq, Ib),
        0x46 => e!("vperm2i128", Vqq, Hqq, Wqq, Ib).flag(VEX),
        0x4A => e!("vblendvps", Vx, Hx, Wx, Lx).flag(VEX),
        0x4B => e!("vblendvpd", Vx, Hx, Wx, Lx).flag(VEX),
        0x4C => e!("vpblendvb", Vx, Hx, Wx, Lx).flag(VEX),
        0x60 => e!("vpcmpestrm", Vdq, Wdq, Ib),
        0x61 => e!("vpcmpestri", Vdq, Wdq, Ib),
        0x62 => e!("vpcmpistrm", Vdq, Wdq, Ib),
        0x63 => e!("vpcmpistri", Vdq, Wdq, Ib),
        0xDF => e!("vaeskeygenassist", Vdq, Wdq, Ib),
    );
    t
}

// ───────────────────────────── Tables ─────────────────────────────

pub static ONE_BYTE_32: [Entry; 256] = one_byte_32();
pub static ONE_BYTE_64: [Entry; 256] = one_byte_64();
pub static MAP_0F: Map = map_0f();
pub static MAP_0F38: Map = map_0f38();
pub static MAP_0F3A: Map = map_0f3a();

#[derive(Debug)]
pub struct Encoding {
    pub bytes: Vec<u8>, // mandatory prefix, escapes, opcode
    pub vex: bool,  // needs a VEX prefix, which packs the prefix and escape bytes
}

/// Does a table cell such as "movd/q" or "CBW/CWDE/CDQE" contain `want`?
fn names_match(cell: &str, want: &str) -> bool {
    let mut parts = cell.split('/');
    let first = parts.next().unwrap_or("");
    first.eq_ignore_ascii_case(want)
        || parts.any(|p| {
            if p.len() == 1 {
                // "ps/d" means "ps" or "pd"
                format!("{}{}", &first[..first.len() - 1], p).eq_ignore_ascii_case(want)
            } else {
                p.eq_ignore_ascii_case(want)
            }
        })
}

/// Every 64-bit mode encoding of a mnemonic (groups and x87 are not covered).
pub fn encodings(want: &str) -> Vec<Encoding> {
    let mut out = Vec::new();
    let mut check = |e: &Entry, bytes: Vec<u8>| {
        if e.kind == Kind::Invalid || e.kind == Kind::Prefix {
            return;
        }
        if names_match(e.name, want) {
            // lowercase "v..." names are the VEX spelling
            let vex = e.flags & VEX != 0 || e.name.starts_with('v');
            out.push(Encoding { bytes, vex });
        } else if e.flags & VEX == 0 && e.name.starts_with('v') && names_match(&e.name[1..], want) {
            // legacy SSE spelling, without the "v"
            out.push(Encoding { bytes, vex: false });
        }
    };

    for op in 0..=255u8 {
        check(&ONE_BYTE_64[op as usize], vec![op]);
    }

    let maps: [(&Map, &[u8]); 3] = [
        (&MAP_0F, &[0x0F]),
        (&MAP_0F38, &[0x0F, 0x38]),
        (&MAP_0F3A, &[0x0F, 0x3A]),
    ];
    let prefixes: [&[u8]; 5] = [&[], &[0x66], &[0xF3], &[0xF2], &[0x66, 0xF2]];
    for (map, escape) in maps {
        for (column, prefix) in map.iter().zip(prefixes) {
            for op in 0..=255u8 {
                check(&column[op as usize], [prefix, escape, &[op]].concat());
            }
        }
    }
    out
}

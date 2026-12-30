use super::super::format::InstructionFormat;
use super::displacement::get_displacement_size;
use super::immediate::get_immediate_size;
use super::modr_m::is_modr_m_required;
use super::opcode_table::{Encoding, encodings};
use super::sib::needs_sib_byte;
use crate::parser::parse_asm::{Word, WordKind};
use crate::semantic_analyzer::statement_types::Instruction;
use crate::semantic_analyzer::token::TokenType;
// This is the docs in general: https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html
// This is the docs for this specific format structure: https://cdrdv2.intel.com/v1/dl/getContent/671110?_gl=1*50rps5*_ga*MTQxMjgwMDUwMi4xNzk4MzcxMTI2*_ga_HVBGF9XT5H*czE3OTgzNzExMjUkbzEkZzAkdDE3OTgzNzExMjUkajYwJGwwJGgw

#[derive(Default, Debug)]
pub struct Intel64AI32 {
    prefix: Vec<u8>,                                // Optional
    op_code: Vec<u8>,                               // It can be from 1 to 3 bytes
    modr_m: Option<u8>,                             // It is one byte and only used when required
    sib: Option<u8>,                                // Same idea as before
    displacement: Vec<u8>,                          // It is an adress and it can be from 0 to 4
                                                    // bytes
    immediate: Vec<u8>,                             // Same idea as before
}

impl Intel64AI32 {
    pub fn get_length(&self) -> usize {
        let mut length = 0;
        
        if self.prefix.len() <= 4 {
            length += self.prefix.len();
        } else {
            //Error
            todo!();
        }

        if self.op_code.len() > 3 || self.op_code.len() < 1 {
            //Error
            todo!();
        } else {
            length += self.op_code.len();
        }

        if self.modr_m.is_some() {
            length += 1;
        }

        if self.sib.is_some() {
            length += 1;
        }

        if matches!(self.displacement.len(), 0 | 1 | 2 | 4) {
            length += self.displacement.len();
        } else {
            //Error
            todo!();
        }

        if matches!(self.immediate.len(), 0 | 1 | 2 | 4 | 8) {
            length += self.immediate.len();
        } else {
            //Error
            todo!();
        }

        length
    }

    fn from_encoding(e: &Encoding) -> Option<Self> {
        if e.vex {
            return None;
        }

        let n = e.bytes.iter().take_while(|b| matches!(**b, 0x66 | 0xF2 | 0xF3)).count();
        let (prefix, op_code) = e.bytes.split_at(n);
        Some(Self {
            prefix: prefix.to_vec(),
            op_code: op_code.to_vec(),
            ..Default::default()
        })
    }
}

pub(super) fn register_bits(name: &str) -> Option<u32> {
    match name.to_ascii_lowercase().as_str() {
        "al" | "ah" | "bl" | "bh" | "cl" | "ch" | "dl" | "dh"
        | "sil" | "dil" | "spl" | "bpl"
        | "r8b" | "r9b" | "r10b" | "r11b" | "r12b" | "r13b" | "r14b" | "r15b" => Some(8),
        "ax" | "bx" | "cx" | "dx" | "si" | "di" | "sp" | "bp"
        | "r8w" | "r9w" | "r10w" | "r11w" | "r12w" | "r13w" | "r14w" | "r15w" => Some(16),
        "eax" | "ebx" | "ecx" | "edx" | "esi" | "edi" | "esp" | "ebp"
        | "r8d" | "r9d" | "r10d" | "r11d" | "r12d" | "r13d" | "r14d" | "r15d" => Some(32),
        "rax" | "rbx" | "rcx" | "rdx" | "rsi" | "rdi" | "rsp" | "rbp"
        | "r8" | "r9" | "r10" | "r11" | "r12" | "r13" | "r14" | "r15" => Some(64),
        _ => None,
    }
}

pub(super) fn is_memory_operand(operand: &[Word]) -> bool {
    operand.iter().any(|w| w.kind != WordKind::Str && w.word == "[")
}

pub(super) fn parse_int_literal(s: &str) -> Option<i64> {
    let s = s.trim();
    if let Ok(val) = s.parse::<i64>() {
        return Some(val);
    }

    let (negative, rest) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else {
        (false, s)
    };

    if let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        if let Ok(val) = i64::from_str_radix(hex, 16) {
            return Some(if negative { val.wrapping_neg() } else { val });
        }
        if !negative {
            if let Ok(val) = u64::from_str_radix(hex, 16) {
                return Some(val as i64);
            }
        }
        return None;
    }

    if !negative {
        if let Ok(val) = rest.parse::<u64>() {
            return Some(val as i64);
        }
    }
    None
}

fn base_instruction(instruction: &Instruction, disp_len: usize) -> Intel64AI32 {
    match instruction.mnemonic {
        // DEC r/m lives in opcode groups 4 (0xFE) and 5 (0xFF), not covered by encodings().
        TokenType::Dec => Intel64AI32 {
            op_code: vec![0xFF],
            ..Default::default()
        },
        TokenType::JumpEqual | TokenType::JumpNotEqual => {
            let lookup_name = if instruction.mnemonic == TokenType::JumpEqual { "jz" } else { "jnz" };
            let candidates: Vec<Intel64AI32> = encodings(lookup_name)
                .iter()
                .filter_map(Intel64AI32::from_encoding)
                .collect();
            if disp_len == 4 {
                candidates
                    .into_iter()
                    .find(|ins| ins.op_code.len() == 2)
                    .expect("no near encoding for conditional jump")
            } else {
                candidates
                    .into_iter()
                    .find(|ins| ins.op_code.len() == 1)
                    .expect("no short encoding for conditional jump")
            }
        }
        _ => encodings(&instruction.mnemonic.to_str())
            .iter()
            .find_map(Intel64AI32::from_encoding)
            .expect("no non-VEX encoding for this mnemonic"),
    }
}

pub fn intel_get_formated_instruction(instruction: Instruction, file_name: String) -> InstructionFormat {
    let disp_len = get_displacement_size(&instruction);
    let imm_len = get_immediate_size(&instruction);
    let mut formated_instruction = base_instruction(&instruction, disp_len);

    if is_modr_m_required(instruction.clone(), file_name) {
        formated_instruction.modr_m = Some(0);
    }

    if needs_sib_byte(instruction.clone()) {
        formated_instruction.sib = Some(0);
    }

    formated_instruction.displacement = vec![0; disp_len];
    formated_instruction.immediate = vec![0; imm_len];

    InstructionFormat::Intel64AI32(formated_instruction)
}

use crate::parser::parse_asm::{Word, WordKind};
use crate::semantic_analyzer::statement_types::Instruction;
use crate::semantic_analyzer::token::TokenType;

use super::format::{is_memory_operand, parse_int_literal, register_bits};

// dest is the destination size in bits
pub fn imm_size(is_mov: bool, dest: u32, value: i64) -> usize {
    let fits_i8 = i8::try_from(value).is_ok();
    let fits_i32 = i32::try_from(value).is_ok();

    match dest {
        8 => 1,
        _ if !is_mov && fits_i8 => 1,   // add, sub, cmp
        16 => 2,
        64 if is_mov && !fits_i32 => 8, // register destination only
        _ => 4,
    }
}

fn operand_size_bits(operand: &[Word]) -> u32 {
    for word in operand {
        match word.word.to_ascii_lowercase().as_str() {
            "byte" => return 8,
            "word" => return 16,
            "dword" => return 32,
            "qword" => return 64,
            name => {
                if let Some(bits) = register_bits(name) {
                    return bits;
                }
            }
        }
    }

    // Default to 32-bit immediate when a memory destination has no explicit size qualifier.
    32
}

fn parse_immediate_operand(operand: &[Word]) -> Option<i64> {
    match operand {
        [single] if single.kind == WordKind::Plain => parse_int_literal(&single.word),
        [sign, value]
            if sign.kind == WordKind::Plain
                && value.kind == WordKind::Plain
                && matches!(sign.word.as_str(), "+" | "-") =>
        {
            parse_int_literal(&format!("{}{}", sign.word, value.word))
        }
        _ => None,
    }
}

pub fn get_immediate_size(instruction: &Instruction) -> usize {
    match instruction.mnemonic {
        TokenType::Return => {
            if parse_immediate_operand(&instruction.get_first_operand()).is_some() {
                return 2; // ret imm16
            }
            0
        }
        TokenType::Move | TokenType::Add | TokenType::Sub | TokenType::Compare => {
            let dest = instruction.get_first_operand();
            let src = instruction.get_second_operand();
            if src.is_empty() || is_memory_operand(&src) {
                return 0;
            }

            let is_mov = instruction.mnemonic == TokenType::Move;
            let dest_bits = operand_size_bits(&dest);
            let is_reg_dest = dest.len() == 1 && register_bits(&dest[0].word).is_some();

            if let Some(value) = parse_immediate_operand(&src) {
                if dest_bits == 64 && is_mov && !is_reg_dest {
                    return 4; // mov m64, imm32 (sign-extended)
                }
                return imm_size(is_mov, dest_bits, value);
            }

            if src.len() != 1 || src[0].kind != WordKind::Plain || register_bits(&src[0].word).is_some() {
                return 0;
            }

            // Unresolved symbol/label immediate in the first pass (e.g. mov eax, sym).
            match dest_bits {
                8 => 1,
                16 => 2,
                _ => 4,
            }
        }
        _ => 0,
    }
}

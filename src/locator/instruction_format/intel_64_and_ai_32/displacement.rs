use crate::parser::parse_asm::{Word, WordKind};
use crate::semantic_analyzer::statement_types::Instruction;
use crate::semantic_analyzer::token::TokenType;

use super::format::{is_memory_operand, parse_int_literal, register_bits};

pub fn get_displacement_size(instruction: &Instruction) -> usize {
    let first = instruction.get_first_operand();
    let second = instruction.get_second_operand();

    if TokenType::is_jump(instruction.mnemonic.clone()) {
        if first.is_empty() {
            return 0;
        }
        if is_memory_operand(&first) {
            return memory_displacement_size(&first);
        }
        if first.len() == 1 && register_bits(&first[0].word).is_some() {
            return 0; // indirect register jump/call (jmp rax, call rbx)
        }
        // Conservative first-pass size for relative jumps/calls before label addresses are known.
        return 4;
    }

    if is_memory_operand(&first) {
        return memory_displacement_size(&first);
    }

    if is_memory_operand(&second) {
        return memory_displacement_size(&second);
    }

    0
}

fn memory_displacement_size(operand: &[Word]) -> usize {
    let tokens = extract_memory_tokens(operand);
    if tokens.is_empty() {
        return 0;
    }

    let mut base: Option<String> = None;
    let mut disp_value: i64 = 0;
    let mut has_numeric_disp = false;
    let mut has_symbol = false;

    let mut i = 0;
    let mut sign: i64 = 1;
    let mut sign_pending = false;

    while i < tokens.len() {
        let tok = tokens[i].as_str();
        match tok {
            "+" => {
                if !sign_pending {
                    sign = 1;
                }
                sign_pending = true;
                i += 1;
            }
            "-" => {
                sign = if sign_pending { -sign } else { -1 };
                sign_pending = true;
                i += 1;
            }
            "*" => {
                // Skip standalone multiplier if encountered out of sequence.
                sign = 1;
                sign_pending = false;
                i += 1;
            }
            _ => {
                let is_scaled = tokens.get(i + 1).is_some_and(|next| next == "*");
                let lower = tok.to_ascii_lowercase();

                if let Some(val) = parse_int_literal(&lower) {
                    if is_scaled {
                        // Handle `scale * reg` (e.g. `4 * rbx`).
                        let rhs = tokens.get(i + 2).map(|s| s.to_ascii_lowercase());
                        if let Some(rhs_tok) = rhs {
                            if register_bits(&rhs_tok).is_none() {
                                if let Some(rhs_val) = parse_int_literal(&rhs_tok) {
                                    disp_value = disp_value.wrapping_add(sign.wrapping_mul(val.wrapping_mul(rhs_val)));
                                    has_numeric_disp = true;
                                } else {
                                    has_symbol = true;
                                }
                            }
                            i += 3;
                        } else {
                            i += 2;
                        }
                    } else {
                        disp_value = disp_value.wrapping_add(sign.wrapping_mul(val));
                        has_numeric_disp = true;
                        i += 1;
                    }
                } else if is_address_register(&lower) {
                    if is_scaled {
                        // `reg * scale` is an index register, not a base register.
                        i += 3;
                    } else if base.is_none() && sign > 0 {
                        base = Some(lower);
                        i += 1;
                    } else {
                        // Additional register acts as the index register.
                        i += 1;
                    }
                } else {
                    has_symbol = true;
                    i += if is_scaled { 3 } else { 1 };
                }

                sign = 1;
                sign_pending = false;
            }
        }
    }

    if has_symbol {
        return 4;
    }

    let Some(base_reg) = base else {
        // [disp32] or [index*scale (+ disp32)] always requires a 4-byte displacement.
        return 4;
    };

    if matches!(base_reg.as_str(), "rip" | "eip") {
        // RIP/EIP-relative addressing always uses a 4-byte displacement.
        return 4;
    }

    if has_numeric_disp && disp_value != 0 {
        return if i8::try_from(disp_value).is_ok() { 1 } else { 4 };
    }

    if matches!(base_reg.as_str(), "ebp" | "rbp" | "r13" | "r13d") {
        // ModR/M mod=00 with r/m=101 (and SIB base=101) is reserved for disp32/RIP-relative.
        return 1;
    }

    0
}

fn is_address_register(name: &str) -> bool {
    matches!(name, "rip" | "eip") || register_bits(name).is_some()
}

fn extract_memory_tokens(operand: &[Word]) -> Vec<String> {
    let mut inside = false;
    let mut tokens = Vec::new();
    for word in operand {
        if word.kind == WordKind::Str {
            continue;
        }
        match word.word.as_str() {
            "[" => inside = true,
            "]" => inside = false,
            other if inside => tokens.push(other.to_string()),
            _ => {}
        }
    }
    tokens
}


use crate::errors::error_code::ErrorCodes;
use crate::report; 
use crate::semantic_analyzer::{statement_types::Instruction, token::TokenType};

pub fn is_modr_m_required(instruction: Instruction, file_name: String) -> bool {
    match instruction.mnemonic {
        TokenType::Move => handle_move(instruction, file_name),
        TokenType::Jump | TokenType::Call => handle_jumps(instruction, file_name),
        TokenType::Add | TokenType::Sub | TokenType::Compare | TokenType::Dec => true,
        TokenType::JumpEqual | TokenType::JumpNotEqual => false,
        TokenType::Return => false,
        _ => false,
    }
}

fn handle_jumps(instruction: Instruction, file_name: String) -> bool {
    if let Some(operand) = instruction.operands.first() {
        if let TokenType::Register(_) = TokenType::from_str(&operand.word) {
            return true;
        } else {
            return false;
        }
    } else {
        report!(file_name, ErrorCodes::MissingEntries, instruction.line, instruction.char_num, "You did not add any operands to: {}", instruction.mnemonic.to_str());
        false
    }
}

fn handle_move(instruction: Instruction, file_name: String) -> bool {
    if let Some(operand) = instruction.operands.last() {
        return instruction.operands.len() == 2 && TokenType::Unknow != TokenType::from_str(&operand.word);
    } else {
        report!(file_name, ErrorCodes::MissingEntries, instruction.line, instruction.char_num, "You did not add any operands to: {}", instruction.mnemonic.to_str());
        false
    }
}

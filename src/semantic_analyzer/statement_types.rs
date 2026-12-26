use crate::errors::error_code::ErrorCodes;
use crate::report;
use super::token::TokenType;

#[derive(Debug, PartialEq, Clone)]
pub struct Instruction {
    pub mnemonic: TokenType,
    pub operands: Vec<String>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Label {
    pub name: String,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Directive {
    pub kind: TokenType,
    pub arguments: Vec<String>,
}

impl Instruction {
    pub fn new(mnemonic: TokenType) -> Self {
        Instruction { mnemonic, operands: Vec::new() }
    }

    pub fn add_arguments(&mut self, argument: String, file_name: &str, line: usize, char_num: usize) {
        if self.get_real_operands_lenght() >= self.get_operands_length() {
            report!(file_name.to_string(), ErrorCodes::OperandsInExcess, line, char_num, "Found more operands than expected: {}", argument);
        } else {    
            self.operands.push(argument);
        }
    }

    pub fn get_operands_length(&self) -> usize {
        match self.mnemonic {
            TokenType::Move | TokenType::Add | TokenType::Minus | TokenType::Compare => 2,
            TokenType::Dec | TokenType::Return => 1,
            _ if TokenType::is_jump(self.mnemonic.clone()) => 1,
            _ => 0,
        }
    }

    pub fn get_real_operands_lenght(&self) -> usize {
        self.operands.len()
    }
}

impl Directive {
    pub fn new(kind: TokenType) -> Self {
        Directive { kind, arguments: Vec::new() }
    }

    pub fn add_arguments(&mut self, argument: String, _file_name: &str, _line: usize, _char_num: usize) {
        self.arguments.push(argument);
    }

    pub fn get_operands_length(&self) -> usize {
        match self.kind {
            TokenType::Bits => 1,
            _ => 0,
        }
    }

    pub fn get_real_operands_length(&self) -> usize {
        self.arguments.len()
    }
}

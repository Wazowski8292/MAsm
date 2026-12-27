use super::token::TokenType;
use crate::errors::error_code::ErrorCodes;
use crate::report;

#[derive(Debug, PartialEq, Clone)]
pub struct Instruction {
    pub mnemonic: TokenType,
    pub operands: Vec<String>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Label {
    pub name: String,
    pub location_counter: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Directive {
    pub kind: TokenType,
    pub arguments: Vec<String>,
}

impl Instruction {
    pub fn new(mnemonic: TokenType) -> Self {
        Instruction {
            mnemonic,
            operands: Vec::new(),
        }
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
        let mut length = 0;
        let mut braquet_nesting = 0;

        for operand in self.operands.iter() {
            match operand.as_str() {
                "[" => braquet_nesting += 1,
                "]" => braquet_nesting -= 1,
                _ if braquet_nesting == 0 => length += 1,
                _ => {}
            }
        }

        length
    }
}

impl Directive {
    pub fn new(kind: TokenType) -> Self {
        Directive {
            kind,
            arguments: Vec::new(),
        }
    }

    pub fn add_arguments(&mut self, argument: String, file_name: &str, line: usize, char_num: usize) {
        if self.get_real_operands_lenght(file_name, line.clone(), char_num.clone()) >= self.get_operands_length() {
            report!(
                file_name.to_string(),
                ErrorCodes::DirArgumentsInExcess,
                line,
                char_num,
                "Found more operands than expected: {}",
                argument
            );
        } else {
            self.arguments.push(argument);
        }
    }

    pub fn get_operands_length(&self) -> usize {
        match self.kind {
            TokenType::Bits => 1,
            _ => 4294967295,
        }
    }

    pub fn get_real_operands_lenght(&self, file_name: &str, line: usize, char_num: usize) -> usize {
        let mut length = 0;

        for operand in self.arguments.iter() {
            match operand.as_str() {
                "[" | "]" => {
                    report!(file_name.to_string(), ErrorCodes::UnexpectedSimbol, line, char_num, "Found incompatible simbol: {}", operand)
                }
                _ => length += 1,
            }
        }

        length
    }
}

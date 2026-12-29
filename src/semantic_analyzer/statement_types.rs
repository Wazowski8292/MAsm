use super::token::TokenType;
use crate::errors::error_code::ErrorCodes;
use crate::parser::parse_asm::Word;
use crate::report;

#[derive(Debug, PartialEq, Clone)]
pub struct Instruction {
    pub mnemonic: TokenType,
    pub operands: Vec<Word>,
    pub line: usize,
    pub char_num: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Label {
    pub name: Word,
    pub location_counter: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Directive {
    pub kind: TokenType,
    pub arguments: Vec<Word>,
    pub line: usize,
    pub char_num: usize,
}

impl Instruction {
    pub fn new(mnemonic: TokenType, line: usize, char_num: usize) -> Self {
        Instruction {
            mnemonic,
            operands: Vec::new(),
            line,
            char_num,
        }
    }

    pub fn add_arguments(&mut self, argument: Word, file_name: &str) {
        if self.get_real_operands_lenght() >= self.get_operands_length() {
            report!(file_name.to_string(), ErrorCodes::OperandsInExcess, argument.line, argument.char_num, "Found more operands than expected: {}", argument.word);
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
            match operand.word.as_str() {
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
    pub fn new(kind: TokenType, line: usize, char_num: usize) -> Self {
        Directive {
            kind,
            arguments: Vec::new(),
            line,
            char_num,
        }
    }

    pub fn add_arguments(&mut self, argument: Word, file_name: &str) {
        if self.get_real_operands_lenght(file_name) >= self.get_operands_length() {
            report!(
                file_name.to_string(),
                ErrorCodes::DirArgumentsInExcess,
                argument.line,
                argument.char_num,
                "Found more operands than expected: {}",
                argument.word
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

    pub fn get_real_operands_lenght(&self, file_name: &str) -> usize {
        let mut length = 0;

        for operand in self.arguments.iter() {
            match operand.word.as_str() {
                "[" | "]" => {
                    report!(file_name.to_string(), ErrorCodes::UnexpectedSimbol, operand.line, operand.char_num, "Found incompatible simbol: {}", operand.word)
                }
                _ => length += 1,
            }
        }

        length
    }
}

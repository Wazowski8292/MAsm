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
        let max_operands = self.get_operands_length();
        let current_group = self.operands.iter().filter(|w| w.word == ",").count();
        let is_excess = if argument.word == "," {
            current_group + 1 >= max_operands
        } else {
            current_group >= max_operands
        };

        if is_excess {
            report!(file_name.to_string(), ErrorCodes::OperandsInExcess, argument.line, argument.char_num, "Found more operands than expected: {}", argument.word);
        } else {
            self.operands.push(argument);
        }
    }

    pub fn get_operands_length(&self) -> usize {
        match self.mnemonic {
            TokenType::Move | TokenType::Add | TokenType::Sub | TokenType::Compare => 2,
            TokenType::Dec | TokenType::Return => 1,
            _ if TokenType::is_jump(self.mnemonic.clone()) => 1,
            _ => 0,
        }
    }

    pub fn get_real_operands_lenght(&self) -> usize {
        self.operands
            .split(|w| w.word == ",")
            .filter(|group| !group.is_empty())
            .count()
    }

    pub fn get_first_operand(&self) -> Vec<Word> {
        self.operands.split(|w| w.word == ",").next().unwrap_or(&[]).to_vec()
    }

    pub fn get_second_operand(&self) -> Vec<Word> {
        self.operands.split(|w| w.word == ",").nth(1).unwrap_or(&[]).to_vec()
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
            _ => 4294967294,
        }
    }

    pub fn get_real_operands_lenght(&self, file_name: &str) -> usize {
        for operand in self.arguments.iter() {
            match operand.word.as_str() {
                "[" | "]" => {
                    report!(file_name.to_string(), ErrorCodes::UnexpectedSimbol, operand.line, operand.char_num, "Found incompatible simbol: {}", operand.word)
                }
                _ => {}
            }
        }

        self.arguments
            .split(|w| w.word == ",")
            .filter(|group| !group.is_empty())
            .count()
    }
}

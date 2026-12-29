use std::{char, usize};

use crate::parser::parse_asm::{Word, WordKind};
use crate::semantic_analyzer::statement_types::{Directive, Instruction, Label};
use crate::semantic_analyzer::token::TokenType;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ResolveType {
    Label,
    External,
}

#[derive(Debug, PartialEq, Clone)]
pub enum TableTypes {
    Instruction(Instruction),
    Label(Label),
    Directive(Directive),
    Unknown,
}

impl TableTypes {
    pub fn from_token(token: TokenType, line: usize, char_num: usize) -> Self {
        if TokenType::is_instruction(token.clone()) {
            return TableTypes::Instruction(Instruction::new(token, line, char_num));
        }

        match token {
            TokenType::LabelDef(name) => TableTypes::Label(Label {
                name: Word{ word: name, line, char_num, kind: WordKind::Str},
                location_counter: 0,
            }),
            _ if TokenType::is_directive(token.clone()) => TableTypes::Directive(Directive::new(token, line, char_num)),
            _ => TableTypes::Unknown,
        }
    }

    pub fn add_arguments(&mut self, argument: Word, file_name: &str) {
        match self {
            TableTypes::Instruction(ins) => ins.add_arguments(argument, file_name),
            TableTypes::Directive(dir) => dir.add_arguments(argument, file_name),
            _ => {}
        }
    }

    pub fn get_name(&self) -> Option<String> {
        match self {
            TableTypes::Label(label) => Some(label.name.word.clone()),
            _ => None,
        }
    }
}

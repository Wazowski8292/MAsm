use crate::semantic_analyzer::statement_types::{Directive, Instruction, Label};
use crate::semantic_analyzer::token::TokenType;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Section {
    Text,
    Data,
    Bss,
}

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
    pub fn from_token(token: TokenType) -> Self {
        if TokenType::is_instruction(token.clone()) {
            return TableTypes::Instruction(Instruction::new(token));
        }

        match token {
            TokenType::LabelDef(name) => TableTypes::Label(Label { name }),
            _ if TokenType::is_directive(token.clone()) => TableTypes::Directive(Directive::new(token)),
            _ => TableTypes::Unknown,
        }
    }

    pub fn add_arguments(&mut self, argument: String, file_name: &str, line: usize, char_num: usize) {
        match self {
            TableTypes::Instruction(ins) => ins.add_arguments(argument, file_name, line, char_num),
            TableTypes::Directive(dir) => dir.add_arguments(argument, file_name, line, char_num),
            _ => {}
        }
    }

    pub fn get_name(&self) -> Option<String> {
        match self {
            TableTypes::Label(label) => Some(label.name.clone()),
            _ => None,
        }
    }
}

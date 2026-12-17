use crate::semantic_analyzer::token::TokenType;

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

    pub fn add_arguments(&mut self, argument: String, _file_name: &str, _line: usize, _char_num: usize) {
        self.operands.push(argument);
    }
}

impl Directive {
    pub fn new(kind: TokenType) -> Self {
        Directive { kind, arguments: Vec::new() }
    }

    pub fn add_arguments(&mut self, argument: String, _file_name: &str, _line: usize, _char_num: usize) {
        self.arguments.push(argument);
    }
}

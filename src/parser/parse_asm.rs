use super::flag_parser::Flags;

enum Parsed {
    Word(String),
    Line(Vec<String>),
}

struct AsmParser {
    output: Vec<Parsed>,
    flags: Vec<Flags>,
}

impl AsmParser {
    pub fn new(flags: Vec<Flags>) -> Self {
        Self {
            output: vec![],
            flags
        }
    } 

    pub fn parse_asm(&mut self) {

    }
}

pub fn parse_assembly(flags: Vec<Flags>) {
    let mut asm_parser = AsmParser::new(flags);
     asm_parser.parse_asm();
}

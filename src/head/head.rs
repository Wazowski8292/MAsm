use crate::parser::flag_parser::{parse_flags, Flags};
use crate::parser::parse_asm::parse_assembly;

struct Head {
    flags: Vec<Flags>
}

impl Head {
    pub fn new() -> Self {
        Self {
            flags: vec![],
        }
    }

    pub fn assemble(&mut self, arguments: Vec<String>) {
        self.flags = parse_flags(arguments);
        let parsed_output = parse_assembly(self.flags.clone());
    }
}

pub fn start_head(arguments: Vec<String>) {
    let mut head = Head::new();
    head.assemble(arguments);
}

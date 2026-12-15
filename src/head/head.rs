use crate::parser::flag_parser::{parse_flags, Flags};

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
    }
}

pub fn start_head(arguments: Vec<String>) {
    let mut head = Head::new();
    head.assemble(arguments);
}

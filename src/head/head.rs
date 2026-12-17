use crate::errors::error_code::ErrorCodes;
use crate::parser::flag_parser::parse_flags;
use crate::parser::flags::Flags;
use crate::parser::parse_asm::parse_assembly;
use crate::report;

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
        match parse_flags(arguments) {
            Ok(result) => self.flags = result,
            Err(error) => {report!("".to_string(), ErrorCodes::NoFilePassed,0, 0, "{error}"); return;}
        }

        let parsed_output = parse_assembly(self.flags.clone());

    }
}

pub fn start_head(arguments: Vec<String>) {
    let mut head = Head::new();
    head.assemble(arguments);
}

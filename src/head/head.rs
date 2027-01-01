use crate::errors::error_code::ErrorCodes;
use crate::errors::error_handler;
use crate::locator::locator::start_first_pass;
use crate::parser::flag_parser::parse_flags;
use crate::parser::flags::Flags;
use crate::parser::parse_asm::parse_assembly;
use crate::semantic_analyzer::analyzer::start_semantic_analyzer;
use crate::translator::translator::start_translate;

use crate::report;

struct Head {
    flags: Vec<Flags>,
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
            Err(error) => {
                report!("".to_string(), ErrorCodes::NoFilePassed, 0, 0, "{error}");
                return;
            }
        }

        let parsed_output = parse_assembly(self.flags.clone()).expect("Error");
        let lexical_output = start_semantic_analyzer(self.flags.clone(), parsed_output.clone());

        let has_diag_err =
            Self::print_errors_and_warnings(self.flags.contains(&Flags::NoWarnings), self.flags.contains(&Flags::StrictWarnings));
        if has_diag_err {
            return;
        }

        let locator_output = start_first_pass(self.flags.clone(), lexical_output);
        let _translator_output = start_translate(self.flags.clone(), locator_output);
    }

    fn print_errors_and_warnings(no_warnings: bool, compile_without_warngins: bool) -> bool {
        let mut blocked = false;
        if !no_warnings && error_handler::with_handler(|h| h.has_warnings()) {
            error_handler::with_handler(|h| h.print_all_warnings());
            blocked |= compile_without_warngins;
        }
        if error_handler::with_handler(|h| h.has_errors()) {
            error_handler::with_handler(|h| h.print_all_errors());
            blocked = true;
        }
        
        blocked
    }
}

pub fn start_head(arguments: Vec<String>) {
    let mut head = Head::new();
    head.assemble(arguments);
}

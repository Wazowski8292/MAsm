use crate::report;
use crate::errors::error_code::ErrorCodes;
use super::flags::Flags;

struct FlagParser {
    included_flags: Vec<Flags>,
}

impl FlagParser {
    pub fn new() -> Self {
        Self {
            included_flags: vec![],
        }
    }

    pub fn parse(&mut self, arguments: Vec<String>) {
        for arg in arguments.iter() {
            match Flags::from_string(arg) {
                Some(flag) => {
                    if !self.included_flags.contains(&flag) {
                        self.included_flags.push(flag.clone());
                    }

                    if flag.clone() == Flags::VerboseDebug {
                        for tmp_flag in Flags::ALL.iter() {
                            self.included_flags.push(tmp_flag.clone());
                        }
                    }
                },
                _ => report!("".to_string(), ErrorCodes::UndefinedTag, 0, 0, "Undefined simbol: {arg}"),
            }
        }
    }

    pub fn get_flags(&self) -> Result<Vec<Flags>, String> {
        if let Some(_) = self.included_flags.iter().find_map(|flag| match flag {
            Flags::FileName(name) => Some(name),
            _ => None,
        }) {
            return Ok(self.included_flags.clone());
        }

        if self.included_flags.contains(&Flags::Help) {
            Self::help_print();
        }
        
        Err("No file was included".to_string())
    }

    fn help_print() {
        println!(
            "

            MonkeyC is a simple assembler design for my compiler MonkeyC. 

            The tags are:

            -h or --help: This print out this text.

            ## Assembler

            ### Warnings //TODO

            -nwar or --no-warnings: This eliminates all the possible warnings the assembler returns.
            -swar or --strict-warnings: This doesn't let you assemble with warnings.


            ## Compiler development

            -dd or -v: This will do every debug print with 1 flag.
            -pd: This shows the output of the parser ones it has all ready proces the code.
            -sd: This shows the output of the semantic debuger and all of the vatiables when the process is finished.


            If you want some extra information or just want to look at the documentation you can read 
            the readme and the docs folder or go to this link: https://github.com/Wazowski8292/MAsm

            "
        );
    }
}

pub fn parse_flags(arguments: Vec<String>) -> Result<Vec<Flags>, String> {
    let mut flag_parser = FlagParser::new();
    flag_parser.parse(arguments);
    flag_parser.get_flags() 
}

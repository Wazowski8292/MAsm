use crate::report;
use crate::errors::error_code::ErrorCodes;

#[derive(Clone, PartialEq, Debug)]
pub enum Flags {
    DebugParser,
    FileName(String),
}

impl Flags {
    fn from_string(name: &str) -> Option<Flags> {
        match name {
            "-pd" => Some(Flags::DebugParser),

            _ if name.ends_with(".asm") => Some(Flags::FileName(name.to_string())),
            _ =>  None,
        }
    }
}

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
                Some(flag) if !self.included_flags.contains(&flag) => self.included_flags.push(flag),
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
        
        Err("No file was included".to_string())
    }
}

pub fn parse_flags(arguments: Vec<String>) -> Result<Vec<Flags>, String> {
    let mut flag_parser = FlagParser::new();
    flag_parser.parse(arguments);
    flag_parser.get_flags() 
}

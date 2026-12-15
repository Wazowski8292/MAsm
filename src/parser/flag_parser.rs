#[derive(Clone)]
pub enum Flags {
}

impl Flags {
    fn from_string(name: String) -> Option<Flags> {
        match name {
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
            match Flags::from_string(arg.to_string()) {
                Some(flag) => self.included_flags.push(flag),
                None => todo!(),
            }
        }
    }

    pub fn get_flags(&self) -> Vec<Flags> {
        self.included_flags.clone()
    }
}

pub fn parse_flags(arguments: Vec<String>) -> Vec<Flags> {
    let mut flag_parser = FlagParser::new();
    flag_parser.parse(arguments);
    flag_parser.get_flags()
}

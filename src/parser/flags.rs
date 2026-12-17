#[derive(Clone, PartialEq, Debug)]
pub enum Flags {
    DebugParser,
    DebugSemanticAnalyzer,
    VerboseDebug,
    Help,
    FileName(String),
}

impl Flags {
    pub const ALL: [Flags; 5] = [
        Flags::DebugParser,
        Flags::DebugSemanticAnalyzer,
        Flags::VerboseDebug,
        Flags::Help,
        Flags::FileName(String::new()),
    ];

    pub fn from_string(name: &str) -> Option<Flags> {
        match name {
            "-pd" => Some(Flags::DebugParser),
            "-sd" => Some(Flags::DebugSemanticAnalyzer),
            "-dd" | "-v" => Some(Flags::DebugParser),
            "-h" | "--help" => Some(Flags::Help),

            _ if name.ends_with(".asm") => Some(Flags::FileName(name.to_string())),
            _ =>  None,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Flags {
    DebugParser,
    DebugSemanticAnalyzer,
    VerboseDebug,
    Help,
    FileName(String),

    NoWarnings,
    StrictWarnings,
}

impl Flags {
    pub const ALL: [Flags; 7] = [
        Flags::DebugParser,
        Flags::DebugSemanticAnalyzer,
        Flags::VerboseDebug,
        Flags::Help,
        Flags::FileName(String::new()),
        Flags::NoWarnings,
        Flags::StrictWarnings,
    ];

    pub fn from_string(name: &str) -> Option<Flags> {
        match name {
            "-pd" => Some(Flags::DebugParser),
            "-sd" => Some(Flags::DebugSemanticAnalyzer),
            "-dd" | "-v" => Some(Flags::DebugParser),
            "-h" | "--help" => Some(Flags::Help),

            "-nwar" | "--no-warnings" => Some(Flags::NoWarnings),
            "-swar" | "--strict-warnings" => Some(Flags::StrictWarnings),
 
            _ if name.ends_with(".asm") => Some(Flags::FileName(name.to_string())),
            _ =>  None,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Flags {
    DebugParser,
    DebugSemanticAnalyzer,
    VerboseDebug,
    Help,
    FileName(String),

    NoWarnings,
    StrictWarnings,

    DebugPrintTableFirstPass,
    DebugPrintTableSecondPass,

    CPU(Architectures),
}

impl Flags {
    pub const ALL: [Flags; 10] = [
        Flags::DebugParser,
        Flags::DebugSemanticAnalyzer,
        Flags::VerboseDebug,
        Flags::Help,
        Flags::FileName(String::new()),
        Flags::NoWarnings,
        Flags::StrictWarnings,
        Flags::DebugPrintTableFirstPass,
        Flags::DebugPrintTableSecondPass,
        Flags::CPU(Architectures::Unkown),
    ];

    pub fn from_string(name: &str) -> Option<Flags> {
        match name {
            "-pd" => Some(Flags::DebugParser),
            "-sd" => Some(Flags::DebugSemanticAnalyzer),
            "-dd" | "-v" => Some(Flags::VerboseDebug),
            "-h" | "--help" => Some(Flags::Help),

            "-nwar" | "--no-warnings" => Some(Flags::NoWarnings),
            "-swar" | "--strict-warnings" => Some(Flags::StrictWarnings),

            "-dpt1" | "--debug-print-table-first-pass" => Some(Flags::DebugPrintTableFirstPass),
            "-dpt2" | "--debug-print-table-second-pass" => Some(Flags::DebugPrintTableSecondPass),
            "--intel" => Some(Flags::CPU(Architectures::Intel64AI32)),
            

            _ if name.ends_with(".asm") => Some(Flags::FileName(name.to_string())),
            _ => None,
        }
    }

    pub fn get_cpu_type(&self) -> Option<Architectures> {
        match self {
            Flags::CPU(Architectures::Intel64AI32) => Some(Architectures::Intel64AI32),
            _ => None
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Architectures {
    Intel64AI32,
    Unkown,
}

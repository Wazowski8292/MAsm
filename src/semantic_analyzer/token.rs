#[derive(Debug, PartialEq, Clone)]
pub enum TokenType {
    Move,
    Add,
    Sub,
    Dec,
    Compare,
    Jump,
    JumpEqual,
    JumpNotEqual,
    Call,
    Return,

    Register(String),
    LabelDef(String),

    Section,
    Global,
    DefineByte,
    DefineWord,
    DefineDouble,

    Bits,
    Byte,
    Word,
    Dword,
    Qword,
    Ptr,

    Plus,
    Minus,
    Multiplication,
    Comma,
    Colon,
    LeftBracket,
    RightBracket,

    IntegerLiteral,
    CharLiteral,
    StringLiteral,

    Unknow,
}

impl TokenType {
    pub fn from_str(s: &str) -> Self {
        match s {
            "mov" => TokenType::Move,
            "add" => TokenType::Add,
            "sub" => TokenType::Sub,
            "dec" => TokenType::Dec,
            "cmp" => TokenType::Compare,
            "jmp" => TokenType::Jump,
            "je" => TokenType::JumpEqual,
            "jne" | "jnz"=> TokenType::JumpNotEqual,
            "call" => TokenType::Call,
            "ret" => TokenType::Return,

            "eax" | "ebx" | "ecx" | "edx" | "esi" | "edi" | "esp" | "ebp" => TokenType::Register(s.to_string()),

            "section" => TokenType::Section,
            "global" => TokenType::Global,
            "db" => TokenType::DefineByte,
            "dw" => TokenType::DefineWord,
            "dd" => TokenType::DefineDouble,
    
            "bits" => TokenType::Bits,
            "byte" => TokenType::Byte,
            "word" => TokenType::Word,
            "dword" => TokenType::Dword,
            "qword" => TokenType::Qword,
            "ptr" => TokenType::Ptr,

            "+" => TokenType::Plus,
            "-" => TokenType::Minus,
            "*" => TokenType::Multiplication,
            "," => TokenType::Comma,
            ":" => TokenType::Colon,
            "[" => TokenType::LeftBracket,
            "]" => TokenType::RightBracket,

            _ if s.parse::<i64>().is_ok() => TokenType::IntegerLiteral,
            _ if s.strip_prefix("0x").is_some_and(|h| i64::from_str_radix(h, 16).is_ok()) => TokenType::IntegerLiteral,
            _ if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') => TokenType::StringLiteral,
            _ if s.len() >= 3 && s.starts_with('\'') && s.ends_with('\'') => TokenType::CharLiteral,
            _ if s.len() >= 2 && s.ends_with(':') => TokenType::LabelDef(s[..s.len() - 1].to_string()),

            _ => TokenType::Unknow,
        }
    }

    pub fn to_str(&self) -> String {
        match self {
            TokenType::Move => "mov".to_string(),
            TokenType::Add => "add".to_string(),
            TokenType::Sub => "sub".to_string(),
            TokenType::Dec => "dec".to_string(),
            TokenType::Compare => "cmp".to_string(),
            TokenType::Jump => "jmp".to_string(),
            TokenType::JumpEqual => "je".to_string(),
            TokenType::JumpNotEqual => "jne".to_string(),
            TokenType::Call => "call".to_string(),
            TokenType::Return => "ret".to_string(),

            TokenType::Register(name) => name.clone(),
            TokenType::LabelDef(name) => format!("{}:", name),

            TokenType::Section => "section".to_string(),
            TokenType::Global => "global".to_string(),
            TokenType::DefineByte => "db".to_string(),
            TokenType::DefineWord => "dw".to_string(),
            TokenType::DefineDouble => "dd".to_string(),

            TokenType::Bits => "bits".to_string(),
            TokenType::Byte => "byte".to_string(),
            TokenType::Word => "word".to_string(),
            TokenType::Dword => "dword".to_string(),
            TokenType::Qword => "qword".to_string(),
            TokenType::Ptr => "ptr".to_string(),

            TokenType::Plus => "+".to_string(),
            TokenType::Minus => "-".to_string(),
            TokenType::Multiplication => "*".to_string(),
            TokenType::Comma => ",".to_string(),
            TokenType::Colon => ":".to_string(),
            TokenType::LeftBracket => "[".to_string(),
            TokenType::RightBracket => "]".to_string(),

            TokenType::IntegerLiteral => "<integer literal>".to_string(),
            TokenType::CharLiteral => "<char literal>".to_string(),
            TokenType::StringLiteral => "<string literal>".to_string(),

            TokenType::Unknow => "<unknown>".to_string(),
        }
    }

    pub fn is_instruction(token: TokenType) -> bool {
        token == TokenType::Move
            || token == TokenType::Add
            || token == TokenType::Sub
            || token == TokenType::Dec
            || token == TokenType::Compare
            || token == TokenType::Return
            || TokenType::is_jump(token)
    }

    pub fn is_jump(token: TokenType) -> bool {
        token == TokenType::Jump
            || token == TokenType::JumpEqual
            || token == TokenType::JumpNotEqual
            || token == TokenType::Call
    }

    pub fn is_directive(token: TokenType) -> bool {
        token == TokenType::Section
            || token == TokenType::Global
            || token == TokenType::DefineByte
            || token == TokenType::DefineWord
            || token == TokenType::DefineDouble
            || token == TokenType::Bits
    }
}

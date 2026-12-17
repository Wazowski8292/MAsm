pub enum ErrorCodes {
    UndefinedTag,
    NoFilePassed,
}

impl ErrorCodes {
   pub fn code(&self) -> String {
        match self {
            ErrorCodes::UndefinedTag => "[001]".to_string(),
            ErrorCodes::NoFilePassed => "[002]".to_string(),
        }
   } 
}

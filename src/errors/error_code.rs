pub enum ErrorCodes {
    UndefinedTag,
    NoFilePassed,
    UndefinedSimbol,
}

impl ErrorCodes {
   pub fn code(&self) -> String {
        match self {
            ErrorCodes::UndefinedTag => "[001]".to_string(),
            ErrorCodes::NoFilePassed => "[002]".to_string(),
            ErrorCodes::UndefinedSimbol => "[003]".to_string(),
        }
   } 
}

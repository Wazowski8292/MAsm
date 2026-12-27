//  Error codes are organized from where they have been found in the assembler process
//  and you can see it in the first number. You can see what they mean here.
//
//  0: Tag parser
//  1: Parser Errors
//  2: Semantic Errors
//

pub enum ErrorCodes {
    UndefinedTag,
    NoFilePassed,
    UndefinedSimbol,
    OperandsInExcess,
    OperandsInDeficit,
    DirArgumentsInExcess,
    DirArgumentsInDeficit,
    UnexpectedSimbol,
}

impl ErrorCodes {
   pub fn code(&self) -> String {
        match self {
            ErrorCodes::UndefinedTag => "[001]".to_string(),
            ErrorCodes::NoFilePassed => "[002]".to_string(),
            ErrorCodes::UndefinedSimbol => "[201]".to_string(),
            ErrorCodes::OperandsInExcess => "[202]".to_string(),
            ErrorCodes::OperandsInDeficit => "[203]".to_string(),
            ErrorCodes::DirArgumentsInExcess => "[204]".to_string(),
            ErrorCodes::DirArgumentsInDeficit => "[205]".to_string(),
            ErrorCodes::UnexpectedSimbol => "[206]".to_string(),
        }
   } 
}

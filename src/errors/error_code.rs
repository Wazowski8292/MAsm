//  Error codes are organized from where they have been found in the assembler process
//  and you can see it in the first number. You can see what they mean here.
//
//  0: Tag parser
//  1: Parser Errors
//  2: Semantic Errors
//  3: Locator (First pass) 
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
    MissingEntries,

    UnkownTableType,
    UnknownInstructionFormat,
}

impl ErrorCodes {
    pub fn code(&self) -> String {
        match self {
            ErrorCodes::UndefinedTag => "[001]",
            ErrorCodes::NoFilePassed => "[002]",

            ErrorCodes::UndefinedSimbol => "[201]",
            ErrorCodes::OperandsInExcess => "[202]",
            ErrorCodes::OperandsInDeficit => "[203]",
            ErrorCodes::DirArgumentsInExcess => "[204]",
            ErrorCodes::DirArgumentsInDeficit => "[205]",
            ErrorCodes::UnexpectedSimbol => "[206]",
            ErrorCodes::MissingEntries => "[207]",

            ErrorCodes::UnkownTableType => "[301]",
            ErrorCodes::UnknownInstructionFormat => "[302]",
        }.to_string()
    }
}

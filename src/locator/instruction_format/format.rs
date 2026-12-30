use crate::errors::error_code::ErrorCodes;
use crate::report;
use crate::semantic_analyzer::statement_types::Instruction;
use super::intel_64_and_ai_32::format::{intel_get_formated_instruction, Intel64AI32};
use crate::parser::flags::Flags;

pub enum Architectures {
    Intel64AI32,
}

impl Architectures {
    pub fn from_flag(flags: Vec<Flags>) -> Option<Architectures> {
        for flag in flags.iter() {
            match flag {
                Flags::Intel => return Some(Architectures::Intel64AI32),
                _ => continue,
            }
        }
        None
    }
}

pub enum InstructionFormat {
    Intel64AI32(Intel64AI32),
}

impl InstructionFormat {
    pub fn get_length(&self) -> Result<usize, String> {
        match self {
            InstructionFormat::Intel64AI32(intel) => Ok(intel.get_length()),
        }
    }
}

pub fn get_formated_instruction(architecture: Architectures, instruction: Instruction, file_name: String) -> InstructionFormat {
    match architecture {
        Architectures::Intel64AI32 => intel_get_formated_instruction(instruction, file_name),
    }
}

pub fn get_formated_instruction_length(
    architecture: Architectures, instruction: Instruction, file_name: String, line: usize, char_num: usize
) -> usize {
    match get_formated_instruction(architecture, instruction.clone(), file_name.clone()).get_length() {
        Ok(length) => length,
        Err(error) => {
            report!(file_name, ErrorCodes::UnknownInstructionFormat, line, char_num, "{}: {}", error, instruction.mnemonic.to_str());
            return 0;
        }
    }
}

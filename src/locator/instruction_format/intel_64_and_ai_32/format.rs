use super::super::format::InstructionFormat;
use crate::semantic_analyzer::statement_types::Instruction;
use super::opcode_table::{Encoding, encodings};
use super::modr_m::is_modr_m_required;
use super::sib::needs_sib_byte;
// This is the docs in general: https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html
// This is the docs for this specific format structure: https://cdrdv2.intel.com/v1/dl/getContent/671110?_gl=1*50rps5*_ga*MTQxMjgwMDUwMi4xNzk4MzcxMTI2*_ga_HVBGF9XT5H*czE3OTgzNzExMjUkbzEkZzAkdDE3OTgzNzExMjUkajYwJGwwJGgw

#[derive(Default, Debug)]
pub struct Intel64AI32 {
    prefix: Vec<u8>,                                // Optional
    op_code: Vec<u8>,                               // It can be from 1 to 3 bytes
    modr_m: Option<u8>,                             // It is one byte and only used when required
    sib: Option<u8>,                                // Same idea as before
    displacement: Vec<u8>,                          // It is an adress and it can be from 0 to 4
                                                    // bytes
    immediate: Vec<u8>,                             // Same idea as before
    rex: Option<u8>,
}

impl Intel64AI32 {
    pub fn new() -> Self {
        Self { prefix: vec![], op_code: vec![], modr_m: None, sib: None, displacement: vec![], immediate: vec![], rex: None }
    }

    pub fn get_length(&self) -> usize {
        let mut length = 0;
        
        if self.prefix.len() < 4 {
            length += 1;
        } else {
            //Error
            todo!();
        }

        if self.op_code.len() > 3 || self.op_code.len() < 1 {
            //Error
            todo!();
        } else {
            length += self.op_code.len();
        }

        if self.modr_m.is_some() {
            length += 1;
        }

        if self.sib.is_some() {
            length += 1;
        }

        if self.displacement.len() != 0 || self.displacement.len() != 1 || self.displacement.len() != 2 || self.displacement.len() != 4 {
            //Error
            todo!();
        } else {
            length += self.displacement.len();
        }
        
        if self.immediate.len() != 0 || self.immediate.len() != 1 || self.immediate.len() != 2 || self.immediate.len() != 4 {
            //Error
            todo!();
        } else {
            length += self.immediate.len();
        }

        if self.rex.is_some() {
            length += 1;
        }

        length
    }

    fn from_encoding(e: &Encoding) -> Option<Self> {
        if e.vex {
            return None;
        }

        let n = e.bytes.iter().take_while(|b| matches!(**b, 0x66 | 0xF2 | 0xF3)).count();
        let (prefix, op_code) = e.bytes.split_at(n);
        Some(Self {
            prefix: prefix.to_vec(),
            op_code: op_code.to_vec(),
            ..Default::default()
        })
    }
}

pub fn intel_get_formated_instruction(instruction: Instruction, file_name: String) -> InstructionFormat{
    let mut formated_instruction = encodings(&instruction.mnemonic.to_str())
        .iter()
        .find_map(Intel64AI32::from_encoding)
        .expect("no non-VEX encoding for this mnemonic");
    
    if is_modr_m_required(instruction.clone(), file_name) {
        formated_instruction.modr_m = Some(0);
    }

    if needs_sib_byte(instruction.clone()) {
        formated_instruction.sib = Some(0);
    }
    
    InstructionFormat::Intel64AI32(formated_instruction)
}

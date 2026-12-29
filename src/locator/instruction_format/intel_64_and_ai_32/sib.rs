use crate::semantic_analyzer::statement_types::Instruction;

pub fn needs_sib_byte(instruction: Instruction) -> bool {
    instruction.get_operands_length() != instruction.get_real_operands_lenght()
}

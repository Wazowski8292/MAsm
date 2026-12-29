use super::instruction_format::format::{Architectures, get_formated_instruction_length};
use crate::errors::error_code::ErrorCodes;
use crate::report;
use crate::semantic_analyzer::table::TableTypes;
use crate::semantic_analyzer::statement_types::{Directive, Instruction, Label};
use crate::parser::flags::Flags;

pub struct Locator {
    flags: Vec<Flags>,
    file_name: String,
    location_counter: usize,
    table: Vec<TableTypes>
}

impl Locator {
    pub fn new(flags: Vec<Flags>) -> Self {
        let file_name = flags.iter().find_map(|flag| match flag {
            Flags::FileName(name) => Some(name.clone()),
            _ => None,
        });

        let file_name = match file_name {
            Some(name) => name,
            None => todo!(),
        };

        Self {
            flags,
            file_name,
            location_counter: 0,
            table: vec![],
        }
    }

    pub fn get_table(&self) -> Vec<TableTypes> {
        self.table.clone()
    }

    pub fn start_first_pass(&mut self, table: Vec<TableTypes>) {
        for entry in table.clone().iter_mut() {
            self.add_locator(entry);
        }
    }

    fn add_locator(&mut self, entry: &mut TableTypes) {
        match entry {
            TableTypes::Label(label) => self.add_label_locator(label),
            TableTypes::Directive(directive) => self.add_directive_locator(directive),
            TableTypes::Instruction(instruction) => self.add_instruction_locator(instruction),
            TableTypes::Unknown => self.handle_unkown_table_type(),
        }
    }

    fn add_label_locator(&mut self, label: &mut Label) {
        label.location_counter = self.location_counter;
    }

    fn add_directive_locator(&mut self, directive: &mut Directive) {
        let length = 1;

        self.location_counter += length;
    }

    fn add_instruction_locator(&mut self, instruction: &mut Instruction) {
        let length = get_formated_instruction_length(
                    Architectures::Intel64AI32,
                    instruction.clone(),
                    self.file_name.clone(),
                    instruction.line,
                    instruction.char_num,
        );

        self.location_counter += length;
    }

    fn handle_unkown_table_type(&self) {
        unreachable!()
    }
}

pub fn start_first_pass(flags: Vec<Flags>, table: Vec<TableTypes>) -> Vec<TableTypes> {
    let mut locator = Locator::new(flags);
    locator.start_first_pass(table);
    locator.get_table()
}

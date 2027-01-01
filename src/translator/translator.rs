use crate::parser::flags::{Flags, Architectures};
use crate::semantic_analyzer::table::TableTypes;

struct Translator {
    flags: Vec<Flags>,
    file_name: String,
}

impl Translator {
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
        }
    }

    pub fn start_second_pass(&mut self, source_table: Vec<TableTypes>) {
        let Some(architecture) = self.flags.iter().find_map(|flag| flag.get_cpu_type()) else {
            return;
        };

        match architecture {
            Architectures::Intel64AI32 => self.start_intel_translation(source_table),
            Architectures::Unkown => unreachable!(),
        }
    }

    fn start_intel_translation(&mut self, source_table: Vec<TableTypes>) {
        for entry in source_table.iter() {
            todo!()
        }
    }
}

pub fn start_translate(flags: Vec<Flags>, table: Vec<TableTypes>) {
    let mut translator = Translator::new(flags);
    translator.start_second_pass(table);
}

use crate::parser::flags::Flags;
use crate::semantic_analyzer::table::TableTypes;

struct Analyzer {
    file_name: String,
    flags: Vec<Flags>,
    table: Vec<TableTypes>,

}

impl Analyzer {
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
            file_name,
            flags,
            table: vec![],
        }
    }

    pub fn start_analyzing(&mut self) {


    }

    pub fn get_table(&self) -> Vec<TableTypes> {
        if self.flags.contains(&Flags::DebugParser) {
            self.debug();
        }

        self.table.clone()
    }

    pub fn debug(&self) {
        println!("Semantic analyzer: {:#?}", self.table);
    }
}

pub fn start_semantic_analyzer(flags: Vec<Flags>) -> Vec<TableTypes> {
    let mut analyzer = Analyzer::new(flags);
    analyzer.start_analyzing();   
    analyzer.get_table()
}

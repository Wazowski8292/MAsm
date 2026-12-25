use crate::errors::error_code::ErrorCodes;
use crate::parser::flags::Flags;
use crate::parser::parse_asm::Word;
use crate::report;
use super::table::{TableTypes, ResolveType};
use super::token::TokenType;

struct Entry {
    word: Word,
    token_type: TokenType,
    index: Option<ResolveType>,
}

struct Analyzer {
    file_name: String,
    flags: Vec<Flags>,
    table: Vec<TableTypes>,
    pending_labels: Vec<Word>,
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
            pending_labels: vec![],
        }
    }

    pub fn start_analyzing(&mut self, parse: Vec<Vec<Word>>) {
        for line in parse {
            self.parse_line(line);
        }

        self.finish_pending_label_checks();
    }

    fn parse_line(&mut self, line: Vec<Word>) {
        let mut is_new_line = true;

        for word in line {
            self.parse_word(word, is_new_line);
            is_new_line = false;
        }
    }

    fn parse_word(&mut self, word: Word, is_new_line: bool) {
        let token_type = TokenType::from_str(&word.word); 
        let index = Self::resolve_label(&self, word.word.clone());

        let entry = Entry { word, token_type, index };
        if is_new_line {
            self.add_new_entry(entry);
        } else {
            self.add_arguments(entry)
        }
    }

    fn resolve_label(&self, label: String) -> Option<ResolveType> {
        if self.table.iter().find(|entry| match entry {
            TableTypes::Label(_) => true,
            _ => false
        }).is_some() {
            return Some(ResolveType::Label);
        }
        None 
    }

    fn add_new_entry(&mut self, entry: Entry) {
        let word = entry.word;
        let table_type = TableTypes::from_token(entry.token_type);

        if table_type != TableTypes::Unknown {
            if let TableTypes::Label(_label) = table_type.clone() {
                self.pending_labels.push(word);
            }

            self.table.push(table_type);
        } else {
            report!(self.file_name.clone(), ErrorCodes::UndefinedSimbol, word.line, word.char_num, "Undefined name: {}", word.word);
        }
    }

    fn add_arguments(&mut self, entry: Entry) {
        let word = entry.word;

        self.table.last_mut().unwrap().add_arguments(word.word, &self.file_name, word.line, word.char_num);
    }

    fn finish_pending_label_checks(&self) {
        for check in self.pending_labels.iter() {
            if let None = self.resolve_label(check.word.clone()) {
                report!(self.file_name.clone(), ErrorCodes::UndefinedSimbol, check.line, check.char_num, "Undefined label: {}", check.word);
            }
        }
    }

    pub fn get_table(&self) -> Vec<TableTypes> {
        if self.flags.contains(&Flags::DebugSemanticAnalyzer) {
            self.debug();
        }

        self.table.clone()
    }

    pub fn debug(&self) {
        println!("Semantic analyzer: {:#?}", self.table);
    }
}

pub fn start_semantic_analyzer(flags: Vec<Flags>, parse: Vec<Vec<Word>>) -> Vec<TableTypes> {
    let mut analyzer = Analyzer::new(flags);
    analyzer.start_analyzing(parse);  
    analyzer.get_table()
}

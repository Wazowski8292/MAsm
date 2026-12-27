use super::instruction_format::format::{Architectures, get_formated_instruction_length};
use super::table::{ResolveType, TableTypes};
use super::token::TokenType;
use crate::errors::error_code::ErrorCodes;
use crate::parser::flags::Flags;
use crate::parser::parse_asm::Word;
use crate::report;

struct Entry {
    word: Word,
    token_type: TokenType,
}

struct Analyzer {
    file_name: String,
    flags: Vec<Flags>,
    table: Vec<TableTypes>,
    pending_labels: Vec<Word>,
    locaion_counter: usize,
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
            locaion_counter: 0,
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

        for word in line.clone() {
            self.parse_word(word, is_new_line);
            is_new_line = false;
        }

        self.update_location_counter(line.first());
        self.check_last_line_finished(line.first());
    }

    fn update_location_counter(&mut self, first_word: Option<&Word>) {
        self.locaion_counter += self.get_memory_requiered(first_word);
    }

    fn get_memory_requiered(&self, first_word: Option<&Word>) -> usize {
        if let Some(word) = first_word {
            match self.table.last() {
                Some(TableTypes::Label(_)) => 0,
                Some(TableTypes::Directive(directive)) => 0,
                Some(TableTypes::Instruction(instruction)) => get_formated_instruction_length(
                    Architectures::Intel64AI32,
                    instruction.clone(),
                    self.file_name.clone(),
                    word.line,
                    word.char_num,
                ),
                _ => unreachable!(),
            }
        } else {
            report!(self.file_name.clone(), ErrorCodes::MissingEntries, 0, 0, "How is this possible? No entries found.");
            return 0;
        }
    }

    fn check_last_line_finished(&self, first_word: Option<&Word>) {
        if let Some(word) = first_word {
            match self.table.last() {
                Some(TableTypes::Instruction(instructions)) => {
                    if instructions.get_real_operands_lenght() < instructions.get_operands_length() {
                        report!(
                            self.file_name.clone(),
                            ErrorCodes::OperandsInDeficit,
                            word.line,
                            word.char_num,
                            "Expected more operands for {}",
                            word.word
                        );
                    }
                }
                Some(TableTypes::Directive(directive)) => {
                    if directive.get_real_operands_lenght(&word.word, word.line, word.char_num) < directive.get_operands_length() {
                        report!(
                            self.file_name.clone(),
                            ErrorCodes::OperandsInDeficit,
                            word.line,
                            word.char_num,
                            "Expected more operands for {}",
                            word.word
                        );
                    }
                }
                _ => {}
            }
        }
    }

    fn parse_word(&mut self, word: Word, is_new_line: bool) {
        let token_type = TokenType::from_str(&word.word);

        let entry = Entry {
            word,
            token_type,
        };
        if is_new_line {
            self.add_new_entry(entry);
        } else {
            self.add_arguments(entry)
        }
    }

    fn add_new_entry(&mut self, entry: Entry) {
        let word = entry.word;
        let table_type = TableTypes::from_token(entry.token_type);

        if table_type != TableTypes::Unknown {
            self.table.push(table_type);

            if let Some(TableTypes::Label(label)) = self.table.last_mut() {
                self.pending_labels.push(word);
                label.location_counter = self.locaion_counter;
            }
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
            if let None = self.resolve_label(check.word.clone().replace(":", "")) {
                report!(self.file_name.clone(), ErrorCodes::UndefinedSimbol, check.line, check.char_num, "Undefined label: {}", check.word);
            }
        }
    }

    fn resolve_label(&self, label: String) -> Option<ResolveType> {
        self.table.iter().any(|entry| matches!(entry, TableTypes::Label(found) if found.name == label)).then_some(ResolveType::Label)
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

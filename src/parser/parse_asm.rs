use super::flag_parser::Flags;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Clone)]
pub struct Word {
    pub word: String,
    pub line: Option<usize>,
    pub char_num: Option<usize>,
}

impl Word {
    pub fn new() -> Self {
        Self {
            word: String::default(),
            line: None,
            char_num: None,
        }
    }

    fn clear(&mut self) {
        self.word.clear();
        self.line = None;
        self.char_num = None;
    }
}

struct AsmParser {
    flags: Vec<Flags>,
    file_name: String,
    output: Vec<Vec<Word>>,
}

impl AsmParser {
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
            output: vec![],
        }
    } 

    pub fn parse_asm(&mut self) -> Result<Vec<Vec<Word>>, String> {
        let file = File::open(&self.file_name).map_err(|e| format!("Failed to open '{}': {}", self.file_name, e)).unwrap();
        let reader = BufReader::new(file);

        for (index, line) in reader.lines().enumerate() {
            let line = line.map_err(|e| format!("Failed to read line {}: {}", index + 1, e))?;
            self.parse_line(index + 2, &line);
        }

        Ok(self.output.clone())
    }

    fn parse_line(&mut self, index: usize, line: &str) {
        self.output.push(vec![]);
        let mut current_word = Word::new();
        current_word.line = Some(index);

        for (char_pos, character) in line.chars().enumerate() {
            match character {
                ' ' => {}
                ';' => {}
                _ => current_word.word.push(character),
            }
        }
    }

    fn parse_word(){}
}

pub fn parse_assembly(flags: Vec<Flags>) -> Result<Vec<Vec<Word>>, String> {
    let mut asm_parser = AsmParser::new(flags);
     asm_parser.parse_asm()
}

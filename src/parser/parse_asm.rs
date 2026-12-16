use super::flag_parser::Flags;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WordKind {
    #[default]
    Plain,
    Variable,
    Str,
}

#[derive(Debug, Clone)]
pub struct Word {
    pub word: String,
    pub kind: WordKind,
    pub line: Option<usize>,
    pub char_num: Option<usize>,
}

impl Word {
    pub fn new() -> Self {
        Self {
            word: String::default(),
            kind: WordKind::Plain,
            line: None,
            char_num: None,
        }
    }

    pub fn clear(&mut self) {
        self.word.clear();
        self.kind = WordKind::Plain;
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
            self.parse_line(index + 2, &line)?;
        }
        
        if true || self.flags.contains(&Flags::DebugParser) {
            self.debug_print();
        }


        Ok(self.output.clone())
    }

    fn parse_line(&mut self, index: usize, line: &str) -> Result<(), String> {
        let mut words = Vec::new();
        let mut current = Word::new();
        let mut chars = line.chars().enumerate();

        while let Some((char_pos, character)) = chars.next() {
            match current.kind {
                WordKind::Str => match character {
                    '"' => Self::push_word(&mut words, &mut current),
                    '\\' => {
                        current.word.push(character);
                        if let Some((_, next)) = chars.next() {
                            current.word.push(next);
                        }
                    }
                    _ => current.word.push(character),
                },
                WordKind::Variable => match character {
                    ']' => Self::push_word(&mut words, &mut current),
                    _ => current.word.push(character),
                },
                WordKind::Plain => match character {
                    ' ' | '\t' | ',' => Self::push_word(&mut words, &mut current),
                    ';' => break,
                    '[' | '"' => {
                        Self::push_word(&mut words, &mut current);
                        current.kind = if character == '[' {
                            WordKind::Variable
                        } else {
                            WordKind::Str
                        };
                        current.line = Some(index);
                        current.char_num = Some(char_pos + 1);
                    }
                    _ => {
                        if current.word.is_empty() {
                            current.line = Some(index);
                            current.char_num = Some(char_pos + 1);
                        }
                        current.word.push(character);
                    }
                },
            }
        }

        match current.kind {
            WordKind::Str => return Err(format!("Line {index}: missing closing '\"'")),
            WordKind::Variable => return Err(format!("Line {index}: missing closing ']'")),
            WordKind::Plain => Self::push_word(&mut words, &mut current),
        }

        self.output.push(words);
        Ok(())
    }

    fn push_word(words: &mut Vec<Word>, current: &mut Word) {
        if current.kind != WordKind::Plain || !current.word.is_empty() {
            words.push(current.clone());
        }
        current.clear();
    }

    fn debug_print(&self) {
        println!("Parse output: {:#?}", self.output)
    }
}

pub fn parse_assembly(flags: Vec<Flags>) -> Result<Vec<Vec<Word>>, String> {
    let mut asm_parser = AsmParser::new(flags);
     asm_parser.parse_asm()
}

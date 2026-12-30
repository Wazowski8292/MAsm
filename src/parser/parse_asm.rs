use crate::errors::error_handler::with_handler;
use super::flags::Flags;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WordKind {
    #[default]
    Plain,
    Variable,
    Str,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Word {
    pub word: String,
    pub kind: WordKind,
    pub line: usize,
    pub char_num: usize,
}

impl Word {
    pub fn new() -> Self {
        Self {
            word: String::default(),
            kind: WordKind::Plain,
            line: 0,
            char_num: 0,
        }
    }

    pub fn clear(&mut self) {
        self.word.clear();
        self.kind = WordKind::Plain;
        self.line = 0;
        self.char_num = 0;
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
        let mut file_str: Vec<String> = vec![];
        
        for (index, line) in reader.lines().enumerate() {
            let line = line.map_err(|e| format!("Failed to read line {}: {}", index + 1, e))?;
            self.parse_line(index + 2, &line)?;
            file_str.push(line);
        }

        with_handler(|h| {
            h.set_source(self.file_name.clone(), file_str);
        });
        

        if self.flags.contains(&Flags::DebugParser) {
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
                WordKind::Variable => unreachable!("brackets are split into separate tokens"),
                WordKind::Plain => match character {
                    ' ' | '\t' => Self::push_word(&mut words, &mut current),
                    ';' => break,
                    '"' => {
                        Self::push_word(&mut words, &mut current);
                        current.kind = WordKind::Str;
                        current.line = index;
                        current.char_num = char_pos + 1;
                    }
                    _ => {
                        if current.word.is_empty() {
                            current.line = index;
                            current.char_num = char_pos + 1;
                        }
                        current.word.push(character);
                    }
                },
            }
        }

        match current.kind {
            WordKind::Str => return Err(format!("Line {index}: missing closing '\"'")),
            WordKind::Variable => unreachable!("brackets are split into separate tokens"),
            WordKind::Plain => Self::push_word(&mut words, &mut current),
        }

        let words = Self::split_symbols(words);
        Self::validate_brackets(index, &words)?;

        self.output.push(words);
        Ok(())
    }

    fn is_split_symbol(ch: char) -> bool {
        matches!(ch, '[' | ']' | '+' | '-' | '*' | '/' | ',' | '(' | ')')
    }

    fn split_symbols(words: Vec<Word>) -> Vec<Word> {
        let mut result = Vec::new();

        for word in words {
            if word.kind == WordKind::Str {
                result.push(word);
                continue;
            }

            let mut current = Word::new();
            for (offset, ch) in word.word.chars().enumerate() {
                if Self::is_split_symbol(ch) {
                    Self::push_word(&mut result, &mut current);
                    result.push(Word {
                        word: ch.to_string(),
                        kind: WordKind::Plain,
                        line: word.line,
                        char_num: word.char_num + offset,
                    });
                } else {
                    if current.word.is_empty() {
                        current.line = word.line;
                        current.char_num = word.char_num + offset;
                    }
                    current.word.push(ch);
                }
            }
            Self::push_word(&mut result, &mut current);
        }

        result
    }

    fn validate_brackets(index: usize, words: &[Word]) -> Result<(), String> {
        let mut depth: usize = 0;
        for word in words {
            if word.kind == WordKind::Str {
                continue;
            }
            match word.word.as_str() {
                "[" => depth += 1,
                "]" => {
                    if depth == 0 {
                        return Err(format!("Line {index}: unexpected ']'"));
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
        if depth > 0 {
            return Err(format!("Line {index}: missing closing ']'"));
        }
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

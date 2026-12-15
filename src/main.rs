use masm::parser::flag_parser::parse_flags;
use std::env;

fn main() {
    let arguments: Vec<String> = env::args().collect();
    
    parse_flags(arguments);
}

use masm::head::head::start_head;
use std::env;

fn main() {
    let mut arguments: Vec<String> = env::args().collect();
    arguments = arguments.clone().drain(1..).collect();
    start_head(arguments);
}

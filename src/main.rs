// Advent Of Code 2025 #1

use crate::number::RangeLimitedInt;
use crate::parser::parse_input;

mod number;
mod parser;

fn main() {
    // Executable takes one argument: input file path
    let argv: Vec<String> = std::env::args().collect();
    if argv.len() != 2 {
        println!("Usage: {} <input file path>", argv[0]);
        return;
    }
    // Read input file
    let input_path = &argv[1];
    let input = std::fs::read_to_string(input_path).unwrap();
    // Parse input file
    let res = parse_input(&input);
    if res.is_err() {
        println!("Error: {:?}", res.err().unwrap());
        return;
    }
    let numbers = res.unwrap();
    let mut n = RangeLimitedInt::<0, 99>::new(50).unwrap(); // Starting value
    let mut zero_counter = 0;
    for number in numbers {
        n = n.looped_add(number.into());
        if n.value() == 0 {
            zero_counter += 1;
        }
    }
    println!("Number of times value was zero: {}", zero_counter);
}

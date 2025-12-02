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
    let zero_counter = match count_zeros(input) {
        Some(value) => value,
        None => return,
    };
    println!("Number of times value was zero: {}", zero_counter);
}

fn count_zeros(input: String) -> Option<i32> {
    let res = parse_input(&input);
    if res.is_err() {
        println!("Error: {:?}", res.err().unwrap());
        return None;
    }
    let numbers = res.unwrap();
    let mut n = RangeLimitedInt::<0, 99>::new(50).unwrap();
    let mut zero_counter = 0;
    for number in numbers {
        n = n.looped_add(number.into());
        if n.value() == 0 {
            zero_counter += 1;
        }
    }
    Some(zero_counter)
    }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_zeros() {
        let input1 = "R10\nL20\nR30\nL40\n";
        let result1 = count_zeros(input1.to_string());
        assert!(result1.is_some());
        let count = result1.unwrap();
        assert_eq!(count, 0);

        let input2 = "L50\nR50\nL50\nR50\n";
        let result2 = count_zeros(input2.to_string());
        assert!(result2.is_some());
        let count2 = result2.unwrap();
        assert_eq!(count2, 2);
    }
}
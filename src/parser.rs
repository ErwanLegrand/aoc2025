/*!
    Parse input file contents
    Format: one entry per line
    "Ln" means -n
    "Rn" means +n
    Where 0 <= n <= 99
*/

use crate::number::RangeLimitedInt;

#[derive(Debug)]
pub(crate) enum ParseError {
    WrongOpp,
    WrongNumber,
}

pub(crate) fn parse_input(input: &str) -> Result<Vec<RangeLimitedInt<0, 99>>, ParseError> {
    let mut numbers: Vec<RangeLimitedInt<0, 99>>= Vec::new();
    // Search for \n
    for line in input.lines() {
        match parse_line(line) {
            Ok(num) => numbers.push(num),
            Err(e) => return Err(e),
        }
    }
    Ok(numbers)
}

fn parse_number(s: &str) -> Result<RangeLimitedInt<0, 99>, ParseError> {
    match s.parse::<i32>() {
        Ok(n) => {
            match RangeLimitedInt::<0, 99>::new(n) {
                Ok(rlint) => Ok(rlint),
                Err(_) => Err(ParseError::WrongNumber),
            }
        },
        Err(_) => Err(ParseError::WrongNumber),
    }
}

fn parse_line(line: &str) -> Result<RangeLimitedInt<0, 99>, ParseError> {
    // First character must be either "L" or "R"
    if line.chars().next().unwrap() == 'L' {
        let number_str = &line[1..];
        let parsed = parse_number(number_str)?;
        Ok(RangeLimitedInt::<0, 99>::new(100 - parsed.value()).unwrap())
    } else if line.chars().next().unwrap() == 'R' {
        let number_str = &line[1..];
        let parsed = parse_number(number_str)?;
        Ok(RangeLimitedInt::<0, 99>::new(parsed.value()).unwrap())
    } else {
        Err(ParseError::WrongOpp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_number() {
        assert!(parse_number("50").is_ok());
        assert!(parse_number("100").is_err());
        assert!(parse_number("-1").is_err());
        assert!(parse_number("abc").is_err());
    }

    #[test]
    fn test_parse_line() {
        assert!(parse_line("R50").is_ok());
        assert!(parse_line("L50").is_ok());
        assert!(parse_line("X50").is_err());
        assert!(parse_line("R100").is_err());
        assert!(parse_line("L-1").is_err());
    }

    #[test]
    fn test_parse_input() {
        let input = "R10\nL20\nR30\nL40\n";
        let result = parse_input(input);
        assert!(result.is_ok());
        let numbers = result.unwrap();
        assert_eq!(numbers.len(), 4);
    }
}
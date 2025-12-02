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

pub(crate) fn parse_input(input: &str) -> Result<Vec<RangeLimitedInt<0, 9999>>, (ParseError, usize)> {
    let mut numbers: Vec<RangeLimitedInt<0, 9999>>= Vec::new();
    for (i, line) in input.lines().enumerate() {
        match parse_line(line) {
            Ok(num) => numbers.push(num),
            Err(e) => return Err((e, i)),
        }
    }
    Ok(numbers)
}

fn parse_number(s: &str) -> Result<RangeLimitedInt<0, 9999>, ParseError> {
    match s.parse::<i32>() {
        Ok(n) => {
            match RangeLimitedInt::<0, 9999>::new(n) {
                Ok(rlint) => Ok(rlint),
                Err(_) => Err(ParseError::WrongNumber),
            }
        },
        Err(_) => Err(ParseError::WrongNumber),
    }
}

fn parse_line(line: &str) -> Result<RangeLimitedInt<0, 9999>, ParseError> {
    // First character must be either "L" or "R"
    if let Some(number_str) = line.strip_prefix('L') {
        let parsed = parse_number(number_str)?;
        if parsed.value() == 0 {
            return Ok(RangeLimitedInt::<0, 9999>::new(0).unwrap());
        }
        Ok(RangeLimitedInt::<0, 9999>::new(10000 - parsed.value()).unwrap())
    } else if let Some(number_str) = line.strip_prefix('R') {
        let parsed = parse_number(number_str)?;
        Ok(parsed)
    } else {
        Err(ParseError::WrongOpp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_number() {
        assert!(parse_number("0").is_ok());
        assert!(parse_number("50").is_ok());
        assert!(parse_number("9999").is_ok());
        assert!(parse_number("10000").is_err());
        assert!(parse_number("-1").is_err());
        assert!(parse_number("abc").is_err());
    }

    #[test]
    fn test_parse_line() {
        assert!(parse_line("L0").is_ok());
        assert!(parse_line("R0").is_ok());
        assert!(parse_line("R50").is_ok());
        assert!(parse_line("L50").is_ok());
        assert!(parse_line("X50").is_err());
        assert!(parse_line("L9999").is_ok());
        assert!(parse_line("R9999").is_ok());
        assert!(parse_line("L10000").is_err());
        assert!(parse_line("R10000").is_err());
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
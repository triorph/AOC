extern crate peg;
use aoc_helpers::AOCFileOrParseError;

peg::parser! { pub grammar day2_parser() for str {
    rule char() -> char
        = ['r' | 'o' | 'y' | 'g' | 'b' | 'v' ]
    pub rule parse() -> Vec<char>
        = lines:char() ++ ("") "\n" * { lines }
}}

pub fn parse_data(input: &str) -> Result<Vec<char>, AOCFileOrParseError> {
    if let Ok(ret) = day2_parser::parse(input) {
        Ok(ret)
    } else {
        Err(AOCFileOrParseError)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use pretty_assertions::assert_eq;

    use aoc_helpers::read_input_file;
    #[test]
    fn test_parse() {
        let input_str = read_input_file("data/test_data.txt").unwrap();
        let actual = day2_parser::parse(&input_str).expect("Should parse successfully");
        let expected: Vec<char> = vec!['o', 'b', 'b', 'v', 'b'];
        assert_eq!(expected, actual)
    }
}

extern crate peg;
use aoc_helpers::AOCFileOrParseError;

pub type PasswordInfo = (String, usize, usize);

peg::parser! { pub grammar day8_parser() for str {
    rule number() -> usize
        = n:$(['0'..='9']+) { n.parse().expect(&format!("Was expecting a number string {}", n)[..])}
    rule string() -> String
        = n:$(['a'..='z']+) { n.to_string() }
    pub rule parse() -> PasswordInfo
        = "Seed: " seed:string() "\nPassword start: " start:number() "\nPassword length: " length:number() "\n"* {
            (seed, start, length)
        }
}}

pub fn parse_data(input: &str) -> Result<PasswordInfo, AOCFileOrParseError> {
    if let Ok(ret) = day8_parser::parse(input) {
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
        let actual = day8_parser::parse(&input_str).expect("Should parse successfully");
        let expected = ("abcde".to_string(), 60, 8);
        assert_eq!(expected, actual)
    }
}

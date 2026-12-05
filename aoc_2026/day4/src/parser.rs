extern crate peg;
use aoc_helpers::AOCFileOrParseError;

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
pub enum ColourCode {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

pub type Barcode = Vec<Option<ColourCode>>;

peg::parser! { pub grammar day4_parser() for str {
    rule red() -> ColourCode
        = "r" { ColourCode::Red }
    rule orange() -> ColourCode
        = "o" { ColourCode::Orange }
    rule yellow() -> ColourCode
        = "y" { ColourCode::Yellow }
    rule green() -> ColourCode
        = "g" { ColourCode::Green }
    rule blue() -> ColourCode
        = "b" { ColourCode::Blue }
    rule violet() -> ColourCode
        = "v" { ColourCode::Violet }
    rule known_colour_code() -> Option<ColourCode>
        = code:(red() / orange() / yellow() / green() / blue() / violet()) { Some(code) }
    rule unknown_code() -> Option<ColourCode>
        = "?" { None }
    rule colour_code() -> Option<ColourCode>
        = code:(known_colour_code() / unknown_code()) { code }
    rule barcode() -> Barcode
        = line:colour_code() ++ "" { line }
    pub rule parse() -> Vec<Barcode>
        = lines:barcode() ++ ("\n" +) "\n" * { lines }
}}

pub fn parse_data(input: &str) -> Result<Vec<Vec<Option<ColourCode>>>, AOCFileOrParseError> {
    if let Ok(ret) = day4_parser::parse(input) {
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
        let actual = day4_parser::parse(&input_str).expect("Should parse successfully");
        let expected: Vec<Barcode> = vec![
            vec![
                Some(ColourCode::Red),
                Some(ColourCode::Green),
                Some(ColourCode::Blue),
                Some(ColourCode::Red),
                Some(ColourCode::Green),
                Some(ColourCode::Blue),
                Some(ColourCode::Red),
                Some(ColourCode::Green),
                Some(ColourCode::Blue),
                Some(ColourCode::Red),
            ],
            vec![None, Some(ColourCode::Red), Some(ColourCode::Violet)],
            vec![
                Some(ColourCode::Orange),
                None,
                None,
                Some(ColourCode::Violet),
                None,
                None,
                None,
                Some(ColourCode::Yellow),
            ],
            vec![
                None,
                None,
                Some(ColourCode::Blue),
                Some(ColourCode::Green),
                None,
                Some(ColourCode::Violet),
                None,
                None,
            ],
            vec![
                None,
                None,
                Some(ColourCode::Blue),
                None,
                None,
                None,
                None,
                None,
            ],
            vec![None, None, None],
        ];
        assert_eq!(expected, actual)
    }
}

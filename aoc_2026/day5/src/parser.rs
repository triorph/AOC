extern crate peg;
use crate::microwave_button::MicrowaveButton;
use aoc_helpers::AOCFileOrParseError;

peg::parser! { pub grammar day5_parser() for str {
    rule number() -> usize
        = n:$(['0'..='9']+) { n.parse().expect(&format!("Was expecting a number string {}", n)[..])}
    rule backspace() -> MicrowaveButton
        = "[bksp]" { MicrowaveButton::Backspace }
    rule octal() -> MicrowaveButton
        = "[oct]" { MicrowaveButton::Octal }
    rule append() -> MicrowaveButton
        = "[" n:number() "]" { MicrowaveButton::Append(n) }
    rule multiply() -> MicrowaveButton
        = "[*" n:number() "]" { MicrowaveButton::Multiply(n) }
    rule divide() -> MicrowaveButton
        = "[/" n:number() "]" { MicrowaveButton::Divide(n) }
    rule convert() -> MicrowaveButton
        = "[" source:number() "->" dest:number() "]" { MicrowaveButton::Convert(source, dest) }
    rule button() -> MicrowaveButton
        = button:(append() / multiply() / divide() / convert() / octal() / backspace()) { button }
    pub rule parse() -> Vec<MicrowaveButton>
        = buttons:button() ++ (" " +) "\n" * { buttons }
}}

pub fn parse_data(input: &str) -> Result<Vec<MicrowaveButton>, AOCFileOrParseError> {
    if let Ok(ret) = day5_parser::parse(input) {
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
        let actual = day5_parser::parse(&input_str).expect("Should parse successfully");
        let expected: Vec<MicrowaveButton> = vec![
            MicrowaveButton::Append(9),
            MicrowaveButton::Multiply(9),
            MicrowaveButton::Divide(2),
            MicrowaveButton::Convert(1, 9),
            MicrowaveButton::Octal,
            MicrowaveButton::Backspace,
        ];
        assert_eq!(expected, actual)
    }
}

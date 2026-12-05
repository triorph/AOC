#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub enum MicrowaveButton {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Convert(usize, usize),
    Backspace,
    Octal,
}

fn string_to_number(number_string: &str) -> usize {
    if number_string.is_empty() {
        0
    } else {
        number_string.parse::<usize>().unwrap()
    }
}

fn number_to_string(number: usize) -> String {
    number.to_string()
}

fn string_to_string(number_string: &str) -> String {
    number_to_string(string_to_number(number_string))
}

impl MicrowaveButton {
    pub fn apply_to_number(&self, number: usize) -> usize {
        match self {
            MicrowaveButton::Append(value) => number * 10 + value,
            MicrowaveButton::Multiply(value) => number * value,
            MicrowaveButton::Divide(value) => number / value,
            MicrowaveButton::Convert(source, dest) => string_to_number(
                &number_to_string(number).replace(&source.to_string(), &dest.to_string()),
            ),
            MicrowaveButton::Backspace => number / 10,
            MicrowaveButton::Octal => string_to_number(&format!("{:o}", number)),
        }
    }

    pub fn apply_to_number_part_b(&self, number: usize) -> usize {
        let next_number = self.apply_to_number(number);
        if next_number.to_string().len() > 4 {
            number
        } else {
            next_number
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(2, 123, 1232)]
    #[case(2, 0, 2)]
    fn test_append(#[case] button_value: usize, #[case] input: usize, #[case] expected: usize) {
        let actual = MicrowaveButton::Append(button_value).apply_to_number(input);
        assert_eq!(actual, expected)
    }

    #[rstest]
    #[case(2, 123, 246)]
    #[case(2, 0, 0)]
    fn test_multiply(#[case] button_value: usize, #[case] input: usize, #[case] expected: usize) {
        let actual = MicrowaveButton::Multiply(button_value).apply_to_number(input);
        assert_eq!(actual, expected)
    }

    #[rstest]
    #[case(2, 123, 61)]
    #[case(2, 0, 0)]
    fn test_divide(#[case] button_value: usize, #[case] input: usize, #[case] expected: usize) {
        let actual = MicrowaveButton::Divide(button_value).apply_to_number(input);
        assert_eq!(actual, expected)
    }

    #[rstest]
    #[case(2, 4, 123, 143)]
    #[case(0, 4, 0, 4)]
    fn test_convert(
        #[case] button_source: usize,
        #[case] button_dest: usize,
        #[case] input: usize,
        #[case] expected: usize,
    ) {
        let actual = MicrowaveButton::Convert(button_source, button_dest).apply_to_number(input);
        assert_eq!(actual, expected)
    }

    #[rstest]
    #[case(123, 173)]
    #[case(0, 0)]
    fn test_octal(#[case] input: usize, #[case] expected: usize) {
        let actual = MicrowaveButton::Octal.apply_to_number(input);
        assert_eq!(actual, expected)
    }

    #[rstest]
    #[case(123, 12)]
    #[case(1, 0)]
    #[case(0, 0)]
    fn test_backspace(#[case] input: usize, #[case] expected: usize) {
        let actual = MicrowaveButton::Backspace.apply_to_number(input);
        assert_eq!(actual, expected)
    }
}

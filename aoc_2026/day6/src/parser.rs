extern crate peg;
use aoc_helpers::AOCFileOrParseError;

pub type SourceDest = (usize, Vec<usize>);

peg::parser! { pub grammar skeleton_parser() for str {
    rule number() -> usize
        = n:$(['0'..='9']+) { n.parse().expect(&format!("Was expecting a number string {}", n)[..])}
    rule destinations() -> Vec<usize>
        = destinations:number() ++ "," { destinations }
    rule source_dest() -> (usize, Vec<usize>)
        = source:number() "-" destinations:destinations() { ( source, destinations) }
    pub rule parse() -> Vec<(usize, Vec<usize>)>
        = lines:source_dest() ++ ("\n" +) "\n" * { lines }
}}

pub fn parse_data(input: &str) -> Result<Vec<SourceDest>, AOCFileOrParseError> {
    if let Ok(ret) = skeleton_parser::parse(input) {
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
        let actual = skeleton_parser::parse(&input_str).expect("Should parse successfully");
        let expected: Vec<SourceDest> = vec![
            (7, vec![8]),
            (6, vec![9, 8]),
            (1, vec![4, 6]),
            (5, vec![7, 6, 2]),
            (9, vec![2, 4]),
            (3, vec![1]),
            (8, vec![3]),
        ];
        assert_eq!(expected, actual)
    }
}

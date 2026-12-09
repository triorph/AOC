extern crate peg;
use crate::pcb_tile::PcbTile;
use aoc_helpers::AOCFileOrParseError;

peg::parser! { pub grammar day9_parser() for str {
    rule number() -> usize
        = n:$(['0'..='9']+) { n.parse().expect(&format!("Was expecting a number string {}", n)[..])}
    rule obstruction() -> PcbTile
        = "#" { PcbTile::Obstruction }
    rule damaged() -> PcbTile
        = "." { PcbTile::Damaged }
    rule vertical() -> PcbTile
        = "|" { PcbTile::Vertical }
    rule horizontal() -> PcbTile
        = "-" { PcbTile::Horizontal }
    rule corner_top_left() -> PcbTile
        = "F" { PcbTile::CornerTopLeft }
    rule corner_top_right() -> PcbTile
        = "7" { PcbTile::CornerTopRight }
    rule corner_bottom_left() -> PcbTile
        = "L" { PcbTile::CornerBottomLeft }
    rule corner_bottom_right() -> PcbTile
        = "J" { PcbTile::CornerBottomRight }
    rule pcb_tile() -> PcbTile
        = tile:(obstruction() / damaged() / vertical() / horizontal() / corner_top_left() / corner_top_right() / corner_bottom_left() / corner_bottom_right()) { tile }
    rule line() -> Vec<PcbTile>
        = tiles:pcb_tile() ++ "" { tiles }
    pub rule parse() -> Vec<Vec<PcbTile>>
        = lines:line() ++ ("\n" +) "\n" * { lines }
}}

pub fn parse_data(input: &str) -> Result<Vec<Vec<PcbTile>>, AOCFileOrParseError> {
    if let Ok(ret) = day9_parser::parse(input) {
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
        let actual = day9_parser::parse(&input_str).expect("Should parse successfully");
        // let expected: Vec<usize> = vec![];
        // assert_eq!(expected, actual)
    }
}

extern crate peg;
use aoc_helpers::AOCFileOrParseError;

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub enum Tile {
    Tree,
    Ground,
}

peg::parser! { pub grammar day3_parser() for str {
    rule tree() -> Tile
        = "#" { Tile::Tree }
    rule ground() -> Tile
        = "." { Tile::Ground }
    rule tile() -> Tile
        = tile:(tree() / ground()) { tile }
    rule line() -> Vec<Tile>
        = n:(tile() ++ "")
    pub rule parse() -> Vec<Vec<Tile>>
        = lines:line() ++ ("\n" +) "\n" * { lines }
}}

pub fn parse_data(input: &str) -> Result<Vec<Vec<Tile>>, AOCFileOrParseError> {
    if let Ok(ret) = day3_parser::parse(input) {
        Ok(ret)
    } else {
        Err(AOCFileOrParseError)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(
        "#...#\n.....\n.....\n.....\n#...#", 
        vec![
            vec![Tile::Tree, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Tree],
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
            vec![Tile::Tree, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Tree],
        ]
    )]
    #[case(
        ".#..#\n.....\n.....\n.#..#\n.....", 
        vec![
            vec![Tile::Ground, Tile::Tree, Tile::Ground, Tile::Ground, Tile::Tree],
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
            vec![Tile::Ground, Tile::Tree, Tile::Ground, Tile::Ground, Tile::Tree],
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
        ]
    )]
    #[case(
        ".....\n.....\n.##..\n.##..\n.....",
        vec![
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
            vec![Tile::Ground, Tile::Tree, Tile::Tree, Tile::Ground, Tile::Ground],
            vec![Tile::Ground, Tile::Tree, Tile::Tree, Tile::Ground, Tile::Ground],
            vec![Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground, Tile::Ground],
        ]
    )]
    fn test_parse(#[case] input: &str, #[case] expected: Vec<Vec<Tile>>) {
        let actual = day3_parser::parse(input).expect("Should parse successfully");
        assert_eq!(expected, actual)
    }
}

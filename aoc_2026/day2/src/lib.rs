mod parser;
use std::collections::HashMap;

use crate::parser::parse_data;
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day2 {
    data: Vec<char>,
}

impl AOCCalculator for Day2 {
    fn new(filename: &str) -> Result<Day2, AOCFileOrParseError> {
        Ok(Day2 {
            data: parse_data(&read_input_file(filename)?)?,
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        println!("{}b answer is {:?}", name, self.calculate_day_b());
    }
}

impl Day2 {
    pub fn from(input: &str) -> Day2 {
        Day2 {
            data: input.chars().collect(),
        }
    }

    pub fn distance_to(source: char, dest: char) -> usize {
        if source == dest {
            6
        } else {
            let pattern = ['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];
            let start = pattern
                .iter()
                .enumerate()
                .find(|x| *x.1 == source)
                .unwrap()
                .0;
            let end = pattern
                .iter()
                .skip(start)
                .enumerate()
                .find(|x| *x.1 == dest)
                .unwrap()
                .0;
            end
        }
    }

    fn build_histogram(&self) -> HashMap<char, usize> {
        self.data.iter().fold(HashMap::new(), |mut acc, x| {
            *acc.entry(*x).or_default() += 1;
            acc
        })
    }

    fn calculate_day_a(&self) -> usize {
        [vec!['r'], self.data.clone()]
            .concat()
            .windows(2)
            .map(|x| Day2::distance_to(x[0], x[1]))
            .sum()
    }

    fn next_best_letter(&self, histogram: &HashMap<char, usize>, source: char) -> char {
        let pattern = ['v', 'b', 'g', 'y', 'o', 'r', 'v', 'b', 'g', 'y', 'o', 'r'];
        let start = pattern
            .iter()
            .enumerate()
            .find(|x| *x.1 == source)
            .unwrap()
            .0;
        *pattern
            .iter()
            .skip(start)
            .find(|x| histogram.get(x).unwrap_or(&0) != &0)
            .unwrap()
    }

    fn calculate_day_b(&self) -> usize {
        let mut histogram = self.build_histogram();
        let mut starting_letter = 'r';
        let mut ret = 0;
        while histogram.iter().any(|x| *x.1 > 0) {
            let next_best_letter = self.next_best_letter(&histogram, starting_letter);
            ret += Day2::distance_to(starting_letter, next_best_letter)
                + (histogram.get(&next_best_letter).unwrap_or(&1) - 1) * 6;
            histogram.insert(next_best_letter, 0);
            starting_letter = next_best_letter;
        }
        ret
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case('r', 'r', 6)]
    #[case('r', 'o', 1)]
    #[case('r', 'y', 2)]
    #[case('r', 'g', 3)]
    #[case('r', 'b', 4)]
    #[case('r', 'v', 5)]
    #[case('o', 'r', 5)]
    #[case('o', 'o', 6)]
    #[case('o', 'y', 1)]
    #[case('o', 'g', 2)]
    #[case('o', 'b', 3)]
    #[case('o', 'v', 4)]
    #[case('y', 'r', 4)]
    #[case('y', 'o', 5)]
    #[case('y', 'y', 6)]
    #[case('y', 'g', 1)]
    #[case('y', 'b', 2)]
    #[case('y', 'v', 3)]
    #[case('g', 'r', 3)]
    #[case('g', 'o', 4)]
    #[case('g', 'y', 5)]
    #[case('g', 'g', 6)]
    #[case('g', 'b', 1)]
    #[case('g', 'v', 2)]
    #[case('b', 'r', 2)]
    #[case('b', 'o', 3)]
    #[case('b', 'y', 4)]
    #[case('b', 'g', 5)]
    #[case('b', 'b', 6)]
    #[case('b', 'v', 1)]
    #[case('v', 'r', 1)]
    #[case('v', 'o', 2)]
    #[case('v', 'y', 3)]
    #[case('v', 'g', 4)]
    #[case('v', 'b', 5)]
    #[case('v', 'v', 6)]
    fn test_distance(#[case] source: char, #[case] dest: char, #[case] expected: usize) {
        assert_eq!(Day2::distance_to(source, dest), expected);
    }

    #[test]
    fn test_calculate_day_a() {
        let day2 = Day2::new("data/test_data.txt").unwrap();
        let expected = 16;
        let actual = day2.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_calculate_day_b(#[case] input: &str, #[case] expected: usize) {
        let day2 = Day2::from(input);
        let actual = day2.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let day2 = Day2::new("data/input_data.txt").unwrap();
        let expected = 3681;
        let actual = day2.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        let day2 = Day2::new("data/input_data.txt").unwrap();
        let expected = 5935;
        let actual = day2.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

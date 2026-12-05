mod microwave_button;
mod parser;
use std::collections::HashSet;

use crate::{microwave_button::MicrowaveButton, parser::parse_data};
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day5 {
    buttons: Vec<MicrowaveButton>,
}

impl AOCCalculator for Day5 {
    fn new(filename: &str) -> Result<Day5, AOCFileOrParseError> {
        Ok(Day5 {
            buttons: parse_data(&read_input_file(filename)?)?,
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        println!("{}b answer is {:?}", name, self.calculate_day_b());
    }
}

impl Day5 {
    fn apply_buttons_to_number_part_b(&self, number: usize) -> Vec<usize> {
        self.buttons
            .iter()
            .map(|button| button.apply_to_number_part_b(number))
            .collect()
    }

    fn apply_buttons_to_number(&self, number: usize) -> Vec<usize> {
        self.buttons
            .iter()
            .map(|button| button.apply_to_number(number))
            .collect()
    }

    fn get_next_numbers(&self, starting_numbers: &HashSet<usize>) -> HashSet<usize> {
        let mut ret = HashSet::new();
        ret.extend(starting_numbers);
        for number in starting_numbers.iter() {
            ret.extend(self.apply_buttons_to_number(*number));
        }
        ret
    }

    fn get_next_numbers_part_b(&self, starting_numbers: &HashSet<usize>) -> HashSet<usize> {
        let mut ret = HashSet::new();
        ret.extend(starting_numbers);
        for number in starting_numbers.iter() {
            ret.extend(self.apply_buttons_to_number_part_b(*number));
        }
        ret
    }

    fn calculate_day_a(&self) -> usize {
        (0..3)
            .fold(HashSet::from([0]), |acc, _| self.get_next_numbers(&acc))
            .into_iter()
            .sum()
    }

    fn calculate_day_b(&self) -> usize {
        let mut all_numbers = HashSet::from([0]);
        let mut new_numbers = HashSet::from([0]);
        loop {
            let next_numbers = self.get_next_numbers_part_b(&new_numbers);
            new_numbers = next_numbers
                .difference(&all_numbers)
                .cloned()
                .collect::<HashSet<usize>>();
            all_numbers.extend(next_numbers);
            if new_numbers.is_empty() {
                break;
            }
        }
        all_numbers.into_iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_calculate_day_a() {
        let day5 = Day5::new("data/test_data.txt").unwrap();
        let expected = 4268;
        let actual = day5.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_calculate_day_b() {
        let day5 = Day5::new("data/test_data.txt").unwrap();
        let expected = 35332647;
        let actual = day5.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let day5 = Day5::new("data/input_data.txt").unwrap();
        let expected = 27045;
        let actual = day5.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        let day5 = Day5::new("data/input_data.txt").unwrap();
        let expected = 40365486;
        let actual = day5.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

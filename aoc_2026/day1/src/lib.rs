mod parser;
use std::collections::HashMap;

use crate::parser::parse_data;
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day1 {
    data: Vec<usize>,
}

impl AOCCalculator for Day1 {
    fn new(filename: &str) -> Result<Day1, AOCFileOrParseError> {
        Ok(Day1 {
            data: parse_data(&read_input_file(filename)?)?,
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        println!("{}b answer is {:?}", name, self.calculate_day_b());
    }
}

impl Day1 {
    fn get_sorted_buckets(&self) -> Vec<(usize, usize)> {
        let histogram = self.data.iter().fold(HashMap::new(), |mut acc, x| {
            *acc.entry(*x).or_default() += 1;
            acc
        });
        let mut buckets_to_sort: Vec<(usize, usize)> = histogram.into_iter().collect();
        buckets_to_sort.sort_by_key(|x| x.1);
        buckets_to_sort
    }

    fn calculate_day_a(&self) -> usize {
        self.get_sorted_buckets()
            .iter()
            .rev()
            .take(3)
            .map(|x| x.0)
            .product()
    }

    fn calculate_day_b(&self) -> usize {
        self.get_sorted_buckets()
            .iter()
            .take(3)
            .map(|x| x.0)
            .product()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_calculate_day_a() {
        let day1 = Day1::new("data/test_data.txt").unwrap();
        let expected = 186276;
        let actual = day1.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_calculate_day_b() {
        let day1 = Day1::new("data/test_data.txt").unwrap();
        let expected = 193050;
        let actual = day1.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let day1 = Day1::new("data/input_data.txt").unwrap();
        let expected = 485695285;
        let actual = day1.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        let day1 = Day1::new("data/input_data.txt").unwrap();
        let expected = 104035328;
        let actual = day1.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

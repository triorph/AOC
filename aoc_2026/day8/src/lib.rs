mod parser;
use crate::parser::{parse_data, PasswordInfo};
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day8 {
    seed: String,
    start: usize,
    length: usize,
}

impl AOCCalculator for Day8 {
    fn new(filename: &str) -> Result<Day8, AOCFileOrParseError> {
        let (seed, start, length) = parse_data(&read_input_file(filename)?)?;
        Ok(Day8 {
            seed,
            start,
            length,
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        println!("{}b answer is {:?}", name, self.calculate_day_b());
    }
}

impl Day8 {
    fn expand_seed_to_size(&self) -> String {
        let mut ret = String::with_capacity(self.start + self.length);
        ret.insert_str(0, &self.seed);
        let mut insertion_place = self.seed.len();
        let mut source_place = 0;
        let mut source_size = 1;
        while ret.len() < self.start + self.length - 1 {
            let to_insert = &ret[source_place..source_place + source_size];
            ret.insert_str(
                insertion_place,
                &to_insert.chars().rev().collect::<String>(),
            );
            insertion_place += source_size;
            source_place += 1;
            source_size += 1;
        }
        ret
    }

    fn calculate_day_a(&self) -> String {
        let expanded = self.expand_seed_to_size();
        // example indexes from 1 not 0
        expanded[self.start - 1..self.start + self.length - 1].to_string()
    }

    // We have to go from 100000000000000 + start, which means that we can't just expand the Result
    // in memory and have to do some thinking.
    //
    // Likely the solution goes through some cycles, so its just about thinking about what they will
    // be (or just manually running the code and detecting them)
    fn calculate_day_b(&self) -> String {
        "".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_calculate_day_a() {
        let day8 = Day8::new("data/test_data.txt").unwrap();
        let expected = "dceacbed".to_string();
        let actual = day8.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_calculate_day_b() {
        let day8 = Day8::new("data/test_data.txt").unwrap();
        let expected = "".to_string();
        let actual = day8.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let day8 = Day8::new("data/input_data.txt").unwrap();
        let expected = "fqphvmkbmfbhvmfq".to_string();
        let actual = day8.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        let day8 = Day8::new("data/input_data.txt").unwrap();
        let expected = "".to_string();
        let actual = day8.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

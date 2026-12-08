mod parser;
use crate::parser::parse_data;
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
    fn expand_seed_to_size(&self, offset: usize) -> String {
        let mut ret = String::with_capacity(self.start + self.length + offset);
        ret.insert_str(0, &self.seed);
        // let mut insertion_place = self.seed.len();
        let mut source_place = 0;
        while ret.len() < self.start + self.length + offset - 1 {
            let to_insert = &ret[source_place..(source_place + 1) * 2 - 1];
            let insertion_place = self.seed.len() + source_place * (source_place + 1) / 2;
            ret.insert_str(
                insertion_place,
                &to_insert.chars().rev().collect::<String>(),
            );
            source_place += 1;
            // insertion_place += source_place;
        }
        ret
    }

    fn calculate_day_a(&self) -> String {
        let expanded = self.expand_seed_to_size(0);
        // example indexes from 1 not 0
        expanded[self.start - 1..self.start + self.length - 1].to_string()
    }

    // We have to go from 100_000_000_000_000 + start, which means that we can't just expand the Result
    // in memory and have to do some thinking.
    //
    // One thing to note is that for the 100B position we don't need to actually store all 100B
    // characters, but rather just the source data. The source data goes from i..2*i each iteration,
    // whereas the target location is i*(i - 1)/2..i*(i + 1)/2. To get to i*(i+1)/2 == 100B, we only need
    // i = 10M * sqrt(2). A quick test shows that expanding to size 40_000_000 is reasonably fast, so we
    // should be able to work from this.
    //
    // The location at 100_000_000_000_000 should be half way between
    // i(i-1)/2 * i(i+1)/ where i = 10_000_000,
    // and comes from i..2*i which is 10_000_000..20_000_000,
    fn calculate_day_b(&self) -> String {
        let source_info = self.expand_seed_to_size(40_000_000);
        // find i such that (i * (i - 1)/2)..=(i (i + 1)/2) contains 100B (should be approx sqrt2)
        let i: usize = (14_142_000..14_143_000)
            .find(|i: &u64| {
                (((i * (i - 1)) / 2)..((i * (i + 1)) / 2)).contains(&100_000_000_000_000)
            })
            .unwrap() as usize;
        // find the offset within the source info that gives us 100B
        let offset = (((i * (i - 1)) / 2)..((i * (i + 1)) / 2))
            .enumerate()
            .find(|(_, val)| val == &100_000_000_000_000)
            .unwrap()
            .0;
        let dest_info = source_info[i..(i + 1) * 2 - 1]
            .chars()
            .rev()
            .collect::<String>();

        dest_info[offset - self.seed.len() + self.start + 1
            ..offset - self.seed.len() + self.start + self.length + 1]
            .to_string()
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
        let expected = "edebcaac".to_string();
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
        let expected = "mkbqphhbfmkbqpmv".to_string();
        let actual = day8.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

mod parser;
use crate::parser::{parse_data, Barcode};
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day4 {
    data: Vec<Barcode>,
}

impl AOCCalculator for Day4 {
    fn new(filename: &str) -> Result<Day4, AOCFileOrParseError> {
        Ok(Day4 {
            data: parse_data(&read_input_file(filename)?)?,
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        println!("{}b answer is {:?}", name, self.calculate_day_b());
    }
}

impl Day4 {
    fn test_barcode_with_instruction_len(barcode: &Barcode, instruction_len: usize) -> bool {
        let mut candidate: Barcode = vec![None; instruction_len];
        for i in 0..(barcode.len() / instruction_len + 1) {
            for j in 0..instruction_len {
                if i * instruction_len + j >= barcode.len() {
                    break;
                }
                let barcode_entry = barcode[i * instruction_len + j];

                if candidate[j].is_none() {
                    candidate[j] = barcode_entry;
                } else if barcode_entry.is_some() && barcode_entry != candidate[j] {
                    return false;
                }
            }
        }
        true
    }

    fn shortest_instructions_for_barcode(&self, barcode: &Barcode) -> usize {
        for i in 1..=barcode.len() {
            if Day4::test_barcode_with_instruction_len(barcode, i) {
                return i;
            }
        }
        panic!("Should've found the barcode.len option {:?}", barcode)
    }

    fn calculate_day_a(&self) -> usize {
        self.data
            .iter()
            .map(|barcode| self.shortest_instructions_for_barcode(barcode))
            .sum()
    }

    fn calculate_day_b(&self) -> usize {
        self.shortest_instructions_for_barcode(&self.data.concat())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_calculate_day_a() {
        let day4 = Day4::new("data/test_data.txt").unwrap();
        let expected = 16;
        let actual = day4.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_calculate_day_b() {
        let day4 = Day4::new("data/test_data.txt").unwrap();
        let expected = 29;
        let actual = day4.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let day4 = Day4::new("data/input_data.txt").unwrap();
        let expected = 8052;
        let actual = day4.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        let day4 = Day4::new("data/input_data.txt").unwrap();
        let expected = 1984;
        let actual = day4.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

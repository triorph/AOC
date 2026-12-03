mod parser;
use crate::parser::{parse_data, Tile};
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};
use itertools::Itertools;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day3 {
    data: Vec<Vec<Tile>>,
}

impl AOCCalculator for Day3 {
    fn new(filename: &str) -> Result<Day3, AOCFileOrParseError> {
        Ok(Day3 {
            data: parse_data(&read_input_file(filename)?)?,
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        println!("{}b answer is {:?}", name, self.calculate_day_b());
    }
}

#[derive(Debug)]
struct BoxCoordinates {
    size: usize,
    skew: isize,
    x: usize,
    y: usize,
}

impl Day3 {
    fn get_at_coord(&self, x: isize, y: isize) -> Tile {
        if (0..self.data.len() as isize).contains(&y)
            && (0..self.data[y as usize].len() as isize).contains(&x)
        {
            self.data[y as usize][x as usize]
        } else {
            Tile::Ground
        }
    }
    fn is_square_at_box_coordinates(&self, box_coordinates: &BoxCoordinates) -> bool {
        let x = box_coordinates.x as isize;
        let y = box_coordinates.y as isize;
        let size = box_coordinates.size as isize;
        let skew = box_coordinates.skew;
        let squares = [
            (x, y),
            (x - skew, y + size),
            (x + size, y + skew),
            (x + size - skew, y + size + skew),
        ];
        let ret = squares
            .iter()
            .all(|(x, y)| self.get_at_coord(*x, *y) == Tile::Tree);
        ret
    }

    fn calculate_day_a(&self) -> usize {
        (1..([self.data.len(), self.data[0].len()]
            .into_iter()
            .min()
            .unwrap()))
            .map(|square_size| {
                (0..(self.data[0].len() - square_size))
                    .cartesian_product(0..(self.data[0].len() - square_size))
                    .map(|(x, y)| BoxCoordinates {
                        size: square_size,
                        skew: 0,
                        x,
                        y,
                    })
                    .filter(|box_coordinates| self.is_square_at_box_coordinates(box_coordinates))
                    .count()
            })
            .sum()
    }

    fn calculate_day_b(&self) -> usize {
        (1..([self.data.len(), self.data[0].len()]
            .into_iter()
            .min()
            .unwrap()))
            .map(|square_size| {
                (-(square_size as isize)..square_size as isize)
                    .map(|skew| {
                        (0..(self.data[0].len() - square_size))
                            .cartesian_product(0..(self.data[0].len() - square_size))
                            .map(|(x, y)| BoxCoordinates {
                                size: square_size,
                                skew,
                                x,
                                y,
                            })
                            .filter(|box_coordinates| {
                                self.is_square_at_box_coordinates(box_coordinates)
                            })
                            .count()
                    })
                    .sum::<usize>()
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn day3_from_input(input: &str) -> Day3 {
        Day3 {
            data: parse_data(input).unwrap(),
        }
    }

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    #[case(".....\n.....\n.##..\n.##..\n.....", 1)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case("#..#\n.##.\n.##.\n#..#", 2)]
    #[case("#...#\n.....\n..#.#\n.....\n#.#.#", 2)]
    #[case("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2)]
    #[case(".##..\n.##.#\n.....\n#.##.\n..##.", 2)]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    fn test_calculate_day_a(#[case] input: &str, #[case] expected: usize) {
        let day3 = day3_from_input(input);
        let actual = day3.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#...\n....#\n.....\n#....\n...#.", 1)]
    #[case("..#..\n.....\n#...#\n.....\n..#..", 1)]
    #[case("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1)]
    #[case("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6)]
    #[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5)]
    #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
    fn test_calculate_day_b(#[case] input: &str, #[case] expected: usize) {
        let day3 = day3_from_input(input);
        let actual = day3.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let day3 = Day3::new("data/input_data.txt").unwrap();
        let expected = 309;
        let actual = day3.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        let day3 = Day3::new("data/input_data.txt").unwrap();
        let expected = 1321;
        let actual = day3.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

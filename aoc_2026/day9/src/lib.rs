mod parser;
mod pcb_tile;
use crate::{parser::parse_data, pcb_tile::PcbTile};
use aoc_helpers::point2d::{Neighbours, Point2D};
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};
use itertools::Itertools;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day9 {
    data: Vec<Vec<PcbTile>>,
}

impl AOCCalculator for Day9 {
    fn new(filename: &str) -> Result<Day9, AOCFileOrParseError> {
        Ok(Day9 {
            data: parse_data(&read_input_file(filename)?)?,
        })
    }

    fn print_results(&self, name: &str) {
        let mut obj = self.clone();
        println!("{}a answer is {:?}", name, obj.calculate_day_a());
        println!("{}b answer is {:?}", name, obj.calculate_day_b());
    }
}

impl Day9 {
    fn iter_points(&self) -> Box<dyn Iterator<Item = Point2D>> {
        Box::new(
            (0..self.data.len())
                .cartesian_product(0..self.data[0].len())
                .map(|(y, x)| Point2D::from_usize(x, y)),
        )
    }

    fn get_at_point(&self, p: &Point2D) -> PcbTile {
        if (0..self.data.len() as isize).contains(&p.y)
            && (0..self.data[p.y as usize].len() as isize).contains(&p.x)
        {
            self.data[p.y as usize][p.x as usize]
        } else {
            PcbTile::Obstruction
        }
    }

    fn set_at_point(&mut self, p: &Point2D, pcb_tile: PcbTile) {
        assert!(self.get_at_point(p) == PcbTile::Damaged);
        self.data[p.y as usize][p.x as usize] = pcb_tile
    }

    fn calculate_score(&self) -> usize {
        self.iter_points()
            .map(|p| (1 + p.y + p.x * 1000) as usize * self.get_at_point(&p).get_score())
            .sum::<usize>()
    }

    fn get_valid_neighbours(&self, p: &Point2D) -> Vec<Point2D> {
        let possible_neighbours = p
            .get_neighbours()
            .into_iter()
            .filter(|neighbour| {
                self.get_at_point(neighbour)
                    .get_connected_neighbours(neighbour)
                    .contains(p)
            })
            .collect::<Vec<Point2D>>();
        let must_neighbours = p
            .get_neighbours()
            .into_iter()
            .filter(|neighbour| {
                let neighbour_tile = self.get_at_point(neighbour);
                neighbour_tile != PcbTile::Damaged
                    && neighbour_tile
                        .get_connected_neighbours(neighbour)
                        .contains(p)
            })
            .collect::<Vec<Point2D>>();
        if must_neighbours.len() == 2 {
            must_neighbours
        } else {
            possible_neighbours
        }
    }

    #[allow(dead_code)]
    fn print_board(&self) {
        for y in 0..self.data.len() {
            for x in 0..self.data.len() {
                print!("{}", self.get_at_point(&Point2D::from_usize(x, y)));
            }
            println!();
        }
    }

    fn one_round_fill_in_deterministic(&mut self) -> usize {
        let mut changed = 0;
        for point in self.iter_points() {
            if self.get_at_point(&point) == PcbTile::Damaged {
                let valid_neighbours = self.get_valid_neighbours(&point);
                if let Some(pcb_tile) = PcbTile::GetPcbTileForNeighbours(&point, &valid_neighbours)
                {
                    changed += 1;
                    self.set_at_point(&point, pcb_tile);
                }
            }
        }
        changed
    }

    fn fill_in_deterministic(&mut self) {
        while self.one_round_fill_in_deterministic() > 0 {}
    }

    fn calculate_day_a(&mut self) -> usize {
        self.fill_in_deterministic();
        // self.print_board();
        self.calculate_score()
    }

    fn calculate_day_b(&self) -> usize {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_calculate_day_a() {
        let mut day9 = Day9::new("data/test_data.txt").unwrap();
        let expected = 1853455;
        let actual = day9.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_calculate_day_b() {
        let day9 = Day9::new("data/test_data.txt").unwrap();
        let expected = 2663193;
        let actual = day9.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let mut day9 = Day9::new("data/input_data.txt").unwrap();
        let expected = 7925609561;
        let actual = day9.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        let day9 = Day9::new("data/input_data.txt").unwrap();
        let expected = 0;
        let actual = day9.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

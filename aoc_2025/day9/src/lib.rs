mod parser;
use std::{collections::HashMap, ops::RangeInclusive};

use crate::parser::parse_data;
use aoc_helpers::{point2d::Point2D, read_input_file, AOCCalculator, AOCFileOrParseError};
use itertools::Itertools;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day9 {
    data: Vec<Point2D>,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn all() -> [Direction; 4] {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
    }
}

trait RangeOverlaps {
    fn overlaps(&self, other: &Self) -> bool;
}

impl RangeOverlaps for RangeInclusive<isize> {
    fn overlaps(&self, other: &Self) -> bool {
        self.contains(other.start())
            || self.contains(other.end())
            || other.contains(self.start())
            || other.contains(self.end())
    }
}

impl AOCCalculator for Day9 {
    fn new(filename: &str) -> Result<Day9, AOCFileOrParseError> {
        Ok(Day9 {
            data: parse_data(&read_input_file(filename)?)?,
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        println!("{}b answer is {:?}", name, self.calculate_day_b());
    }
}

impl Day9 {
    fn calculate_day_a(&self) -> usize {
        self.data
            .iter()
            .combinations(2)
            .map(|points| self.get_area_of_points(points[0], points[1]))
            .max()
            .unwrap()
    }

    fn calculate_day_b(&self) -> usize {
        let edges = self.get_edges();
        let range_bounds = self.precalculate_ranges_for_each_direction_and_range(&edges);
        self.data
            .iter()
            .combinations(2)
            .map(|points| (points[0], points[1]))
            .filter(|(a, b)| self.is_inner_rectangle(&range_bounds, a, b))
            .map(|(a, b)| self.get_area_of_points(a, b))
            .max()
            .unwrap()
    }

    fn get_area_of_points(&self, a: &Point2D, b: &Point2D) -> usize {
        ((a.x - b.x).unsigned_abs() + 1) * ((a.y - b.y).unsigned_abs() + 1)
    }

    fn get_edges(&self) -> Vec<(Point2D, Point2D)> {
        [
            self.data
                .windows(2)
                .map(|x| (x[0], x[1]))
                .collect::<Vec<(Point2D, Point2D)>>(),
            vec![(self.data[self.data.len() - 1], self.data[0])],
        ]
        .concat()
    }

    fn is_inner_rectangle(
        &self,
        range_bounds: &HashMap<Direction, HashMap<isize, Vec<RangeInclusive<isize>>>>,
        a: &Point2D,
        b: &Point2D,
    ) -> bool {
        let top_left = Point2D {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
        };
        let top_right = Point2D {
            x: a.x.max(b.x),
            y: a.y.min(b.y),
        };
        let bottom_left = Point2D {
            x: a.x.min(b.x),
            y: a.y.max(b.y),
        };
        let bottom_right = Point2D {
            x: a.x.max(b.x),
            y: a.y.max(b.y),
        };
        self.is_edge_bound_by_any_line(range_bounds, (top_left, bottom_left), Direction::Left)
            && self.is_edge_bound_by_any_line(
                range_bounds,
                (bottom_left, bottom_right),
                Direction::Down,
            )
            && self.is_edge_bound_by_any_line(
                range_bounds,
                (bottom_right, top_right),
                Direction::Right,
            )
            && self.is_edge_bound_by_any_line(range_bounds, (top_right, top_left), Direction::Up)
    }

    fn precalculate_ranges_for_each_direction_and_range(
        &self,
        edges: &[(Point2D, Point2D)],
    ) -> HashMap<Direction, HashMap<isize, Vec<RangeInclusive<isize>>>> {
        Direction::all()
            .into_iter()
            .map(|direction| {
                (
                    direction,
                    self.precalculate_ranges_for_given_direction(edges, direction),
                )
            })
            .collect()
    }

    fn precalculate_ranges_for_given_direction(
        &self,
        edges: &[(Point2D, Point2D)],
        direction: Direction,
    ) -> HashMap<isize, Vec<RangeInclusive<isize>>> {
        let (min_x, min_y, max_x, max_y) = self.get_min_max_values();
        let range = match direction {
            Direction::Up | Direction::Down => min_y..=max_y,
            Direction::Left | Direction::Right => min_x..=max_x,
        };
        range
            .into_iter()
            .map(|relevant_point_value| {
                (
                    relevant_point_value,
                    self.get_ranges_for_direction(edges, relevant_point_value, direction),
                )
            })
            .collect()
    }

    fn get_min_max_values(&self) -> (isize, isize, isize, isize) {
        let min_x = self.data.iter().map(|p| p.x).min().unwrap();
        let max_x = self.data.iter().map(|p| p.x).max().unwrap();
        let min_y = self.data.iter().map(|p| p.y).min().unwrap();
        let max_y = self.data.iter().map(|p| p.y).max().unwrap();
        (min_x, min_y, max_x, max_y)
    }

    fn get_ranges_for_direction(
        &self,
        edges: &[(Point2D, Point2D)],
        relevant_point_value: isize,
        direction: Direction,
    ) -> Vec<RangeInclusive<isize>> {
        edges
            .iter()
            .filter(|(a, b)| match direction {
                Direction::Up => a.y <= relevant_point_value && b.y <= relevant_point_value,
                Direction::Down => a.y >= relevant_point_value && b.y >= relevant_point_value,
                Direction::Left => a.x <= relevant_point_value && b.x <= relevant_point_value,
                Direction::Right => a.x >= relevant_point_value && b.x >= relevant_point_value,
            })
            .fold(vec![], |acc, (a, b)| {
                self.add_to_ranges(
                    &acc,
                    &match direction {
                        Direction::Up | Direction::Down => (a.x.min(b.x))..=a.x.max(b.x),
                        Direction::Left | Direction::Right => (a.y.min(b.y))..=a.y.max(b.y),
                    },
                )
            })
    }

    fn is_edge_bound_by_any_line(
        &self,
        range_bounds: &HashMap<Direction, HashMap<isize, Vec<RangeInclusive<isize>>>>,
        edge: (Point2D, Point2D),
        direction: Direction,
    ) -> bool {
        let range_to_use = match direction {
            Direction::Up | Direction::Down => edge.0.x.min(edge.1.x)..=edge.0.x.max(edge.1.x),
            Direction::Left | Direction::Right => edge.0.y.min(edge.1.y)..=edge.0.y.max(edge.1.y),
        };
        let relevant_point = match direction {
            Direction::Up => edge.0.y.min(edge.0.y),
            Direction::Down => edge.0.y.max(edge.0.y),
            Direction::Left => edge.0.x.min(edge.0.x),
            Direction::Right => edge.0.x.max(edge.0.x),
        };
        let ranges = range_bounds
            .get(&direction)
            .unwrap()
            .get(&relevant_point)
            .unwrap();
        self.is_range_covered_by_ranges(&range_to_use, ranges)
    }

    fn is_range_covered_by_ranges(
        &self,
        range: &RangeInclusive<isize>,
        covers: &[RangeInclusive<isize>],
    ) -> bool {
        covers
            .iter()
            .fold(vec![range.clone()], |acc, x| {
                acc.iter()
                    .flat_map(|range| self.subtract_range(range, x))
                    .collect()
            })
            .is_empty()
    }

    fn subtract_range(
        &self,
        range: &RangeInclusive<isize>,
        to_subtract: &RangeInclusive<isize>,
    ) -> Vec<RangeInclusive<isize>> {
        if range.contains(to_subtract.start()) && range.contains(to_subtract.end()) {
            vec![
                *range.start()..=(to_subtract.start() - 1),
                (to_subtract.end() + 1)..=*range.end(),
            ]
        } else if range.contains(to_subtract.start()) {
            vec![*range.start()..=(to_subtract.start() - 1)]
        } else if range.contains(to_subtract.end()) {
            vec![(to_subtract.end() + 1)..=*range.end()]
        } else if to_subtract.contains(range.start()) && to_subtract.contains(range.end()) {
            vec![]
        } else {
            vec![range.clone()]
        }
        .into_iter()
        .filter(|r| r.end() - r.start() >= 0)
        .collect()
    }

    fn join_ranges(&self, ranges: &[RangeInclusive<isize>]) -> Vec<RangeInclusive<isize>> {
        let ret = ranges.iter().skip(1).fold(
            vec![ranges[0].clone()],
            |ranges_to_add_to, range_to_add| {
                // println!(
                //     "Ranges to add to {:?} and range_to_add {:?}",
                //     ranges_to_add_to, range_to_add
                // );
                let (overlaps, not_overlaps): (Vec<_>, Vec<_>) = ranges_to_add_to
                    .into_iter()
                    .partition(|range| range.overlaps(range_to_add));
                let overlaps = overlaps
                    .into_iter()
                    .flat_map(|range_to_add_to| self.join_range(&range_to_add_to, range_to_add))
                    .unique()
                    .collect();
                [overlaps, not_overlaps].concat()
            },
        );

        ret
    }

    fn add_to_ranges(
        &self,
        ranges: &[RangeInclusive<isize>],
        to_add: &RangeInclusive<isize>,
    ) -> Vec<RangeInclusive<isize>> {
        let (overlaps, not_overlaps): (Vec<_>, Vec<_>) = ranges
            .iter()
            .cloned()
            .partition(|range| range.overlaps(to_add));
        if !overlaps.is_empty() {
            let overlaps = overlaps
                .into_iter()
                .flat_map(|to_add_to| self.join_range(&to_add_to, to_add))
                .unique()
                .collect::<Vec<RangeInclusive<isize>>>();
            [overlaps, not_overlaps].concat()
        } else {
            [vec![to_add.clone()], not_overlaps].concat()
        }
    }

    fn join_range(
        &self,
        range: &RangeInclusive<isize>,
        to_add: &RangeInclusive<isize>,
    ) -> Vec<RangeInclusive<isize>> {
        if range.contains(to_add.start()) && range.contains(to_add.end()) {
            vec![range.clone()]
        } else if range.contains(to_add.start()) {
            vec![*range.start()..=*to_add.end()]
        } else if range.contains(to_add.end()) {
            vec![*to_add.start()..=*range.end()]
        } else if to_add.contains(range.start()) && to_add.contains(range.end()) {
            vec![to_add.clone()]
        } else {
            vec![range.clone(), to_add.clone()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_calculate_day_a() {
        let day9 = Day9::new("data/test_data.txt").unwrap();
        let expected = 50;
        let actual = day9.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_calculate_day_b() {
        let day9 = Day9::new("data/test_data.txt").unwrap();
        let expected = 24;
        let actual = day9.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let day9 = Day9::new("data/input_data.txt").unwrap();
        let expected = 4763932976;
        let actual = day9.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        let day9 = Day9::new("data/input_data.txt").unwrap();
        let expected = 1501292304;
        let actual = day9.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

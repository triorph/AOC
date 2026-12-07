mod parser;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

use crate::parser::{parse_data, SourceDest};
use aoc_helpers::hash_utils::HashVec;
use aoc_helpers::point2d::{Neighbours, Point2D};
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skeleton {
    data: Vec<SourceDest>,
}

impl AOCCalculator for Skeleton {
    fn new(filename: &str) -> Result<Skeleton, AOCFileOrParseError> {
        Ok(Skeleton {
            data: parse_data(&read_input_file(filename)?)?,
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        println!("{}b answer is {:?}", name, self.calculate_day_b());
    }
}

impl Skeleton {
    fn build_connections(&self) -> HashVec<usize, usize> {
        let mut ret = HashVec::new();
        for (source, destinations) in self.data.iter() {
            for destination in destinations.iter() {
                ret.push_if_not_contains(*source, *destination);
                ret.push_if_not_contains(*destination, *source);
            }
        }
        ret
    }

    fn shortest_distances(
        &self,
        connections: &HashVec<usize, usize>,
        starting_node: usize,
    ) -> HashMap<usize, usize> {
        let mut shortest = HashMap::new();
        let mut to_explore = VecDeque::new();
        to_explore.push_front((starting_node, 0));
        while let Some((current_node, current_distance)) = to_explore.pop_front() {
            if let Some(previous_distance) = shortest.get(&current_node) {
                if *previous_distance <= current_distance {
                    continue;
                }
            }
            shortest.insert(current_node, current_distance);
            for next_node in connections.get(&current_node).iter() {
                to_explore.push_back((*next_node, current_distance + 1));
            }
        }
        shortest
    }

    fn get_possible_locations_with_count(
        &self,
        current_locations: &HashSet<&Point2D>,
        count: usize,
    ) -> Vec<Point2D> {
        current_locations
            .iter()
            .flat_map(|location| {
                location
                    .get_neighbours()
                    .iter()
                    .filter(|neighbour| {
                        !current_locations.contains(neighbour)
                            && neighbour
                                .get_neighbours()
                                .iter()
                                .filter(|neighbours_neighbour| {
                                    current_locations.contains(neighbours_neighbour)
                                })
                                .count()
                                >= count
                    })
                    .cloned()
                    .collect::<Vec<Point2D>>()
            })
            .collect()
    }

    fn get_possible_inner_locations(&self, current_locations: &HashSet<&Point2D>) -> Vec<Point2D> {
        self.get_possible_locations_with_count(current_locations, 2)
    }

    fn get_possible_edge_locations(&self, current_locations: &HashSet<&Point2D>) -> Vec<Point2D> {
        self.get_possible_locations_with_count(current_locations, 1)
    }

    fn find_next_node(
        &self,
        connections: &HashVec<usize, usize>,
        built_grid: &HashMap<Point2D, usize>,
        next_point: &Point2D,
        max_connections: usize,
    ) -> Option<usize> {
        let grid_values = built_grid.values().collect::<HashSet<&usize>>();
        let possible_new_connections = next_point
            .get_neighbours()
            .iter()
            .map(|neighbour| built_grid.get(neighbour).cloned())
            .filter(|x| x.is_some())
            .map(|node| connections.get(&node.unwrap()))
            .filter(|candidates| candidates.len() <= max_connections)
            .map(|candidates| {
                candidates
                    .into_iter()
                    .filter(|value| !grid_values.contains(&value))
                    .collect()
            })
            .collect::<Vec<Vec<usize>>>();
        if possible_new_connections.is_empty() {
            return None;
        }
        let mut candidates = possible_new_connections[0]
            .iter()
            .collect::<HashSet<&usize>>();
        for new_connections in possible_new_connections.iter().skip(1) {
            candidates = candidates
                .intersection(&new_connections.iter().collect::<HashSet<&usize>>())
                .cloned()
                .collect::<HashSet<&usize>>();
        }
        if candidates.is_empty() {
            return None;
        }
        assert_eq!(
            candidates.len(),
            1,
            "Reduced down to 1 {candidates:?}, {possible_new_connections:?}, {built_grid:?}"
        );
        Some(*candidates.into_iter().next().unwrap())
    }

    fn fill_to_arbitrary_grid(
        &self,
        connections: &HashVec<usize, usize>,
    ) -> HashMap<Point2D, usize> {
        let (corner, next_nodes) = connections.iter().find(|(_, v)| v.len() == 2).unwrap();
        let mut ret = HashMap::new();
        ret.insert(Point2D { x: 0, y: 0 }, *corner);
        ret.insert(Point2D { x: 1, y: 0 }, next_nodes[0]);
        ret.insert(Point2D { x: 0, y: 1 }, next_nodes[1]);
        while (connections
            .keys()
            .collect::<HashSet<&usize>>()
            .difference(&ret.values().collect::<HashSet<&usize>>()))
        .count()
            > 0
        {
            let current_locations = ret.keys().collect::<HashSet<&Point2D>>();
            for next_point in self
                .get_possible_inner_locations(&current_locations)
                .into_iter()
            {
                if let Some(next_node) = self.find_next_node(connections, &ret, &next_point, 4) {
                    ret.insert(next_point, next_node);
                }
            }
            let current_locations = ret.keys().collect::<HashSet<&Point2D>>();
            for next_point in self
                .get_possible_edge_locations(&current_locations)
                .into_iter()
            {
                if let Some(next_node) = self.find_next_node(connections, &ret, &next_point, 3) {
                    ret.insert(next_point, next_node);
                }
            }
        }

        ret
    }

    fn calculate_day_a(&self) -> usize {
        let connections = self.build_connections();
        let corners = connections
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(k, _)| *k)
            .collect::<Vec<usize>>();
        assert_eq!(
            corners.len(),
            4,
            "Making an assumption that the final result is a square"
        );
        let distances = corners
            .iter()
            .map(|corner| self.shortest_distances(&connections, *corner))
            .collect::<Vec<HashMap<usize, usize>>>();

        for key in connections.keys() {
            if distances
                .iter()
                .skip(1)
                .all(|other| distances[0].get(key) == other.get(key))
            {
                return *key;
            }
        }

        panic!("Didn't find an entry equidistant to all corners");
    }

    fn calculate_day_b(&self) -> usize {
        let grid = self.fill_to_arbitrary_grid(&self.build_connections());
        println!("Grid is {grid:?}");
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_calculate_day_a() {
        let skeleton = Skeleton::new("data/test_data.txt").unwrap();
        let expected = 6;
        let actual = skeleton.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_calculate_day_b() {
        // coordinates to place are:
        // light id 1 goes to 11,20
        // light id 2 goes to 10,22
        // light id 3 goes to 12,20
        //
        // result is, light ID 7 gives us coordinates 12,22
        let skeleton = Skeleton::new("data/test_data.txt").unwrap();
        let expected = 0;
        let actual = skeleton.calculate_day_b();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let skeleton = Skeleton::new("data/input_data.txt").unwrap();
        let expected = 1298;
        let actual = skeleton.calculate_day_a();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_b() {
        // coordinates to place are:
        // light id 1 goes to 47,30
        // light id 2 goes to 29,59
        // light id 3 goes to 56,35
        //
        // Light ID 2026 gives us coordinates ??,??
        let skeleton = Skeleton::new("data/input_data.txt").unwrap();
        let expected = 0;
        let actual = skeleton.calculate_day_b();
        assert_eq!(expected, actual);
    }
}

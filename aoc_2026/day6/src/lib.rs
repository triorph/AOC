mod parser;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

use crate::parser::{parse_data, SourceDest};
use aoc_helpers::hash_utils::HashVec;
use aoc_helpers::point2d::{Neighbours, Point2D};
use aoc_helpers::{read_input_file, AOCCalculator, AOCFileOrParseError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day6 {
    connections: HashVec<usize, usize>,
}

impl AOCCalculator for Day6 {
    fn new(filename: &str) -> Result<Day6, AOCFileOrParseError> {
        let data = parse_data(&read_input_file(filename)?)?;
        Ok(Day6 {
            connections: Day6::build_connections(&data),
        })
    }

    fn print_results(&self, name: &str) {
        println!("{}a answer is {:?}", name, self.calculate_day_a());
        let input_hashmap = HashMap::from([
            (1, Point2D::from_usize(47, 30)),
            (2, Point2D::from_usize(29, 59)),
            (3, Point2D::from_usize(56, 35)),
        ]);
        println!(
            "{}b answer is {:?}",
            name,
            self.calculate_day_b(&input_hashmap, 2026)
        );
    }
}

impl Day6 {
    pub fn build_connections(data: &[SourceDest]) -> HashVec<usize, usize> {
        let mut ret = HashVec::new();
        for (source, destinations) in data.iter() {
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

    fn is_node_edge(&self, node: usize) -> bool {
        self.connections.get(&node).len() == 3
    }

    fn is_node_corner(&self, node: usize) -> bool {
        self.connections.get(&node).len() == 2
    }

    fn is_node_inner(&self, node: usize) -> bool {
        self.connections.get(&node).len() == 4
    }

    fn find_next_node(
        &self,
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
            .map(|node| self.connections.get(&node.unwrap()))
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

    fn fill_edges(&self) -> (HashMap<Point2D, usize>, HashMap<usize, Point2D>) {
        let corners = self.get_corners();
        let mut grid = HashMap::new();
        let mut back_grid = HashMap::new();
        let mut last_visited_node = self.connections.get(&corners[0])[0];
        grid.insert(Point2D { x: 0, y: 0 }, corners[0]);
        back_grid.insert(corners[0], Point2D { x: 0, y: 0 });
        grid.insert(Point2D { x: 1, y: 0 }, last_visited_node);
        back_grid.insert(last_visited_node, Point2D { x: 1, y: 0 });
        let mut visited = HashSet::new();
        visited.insert(corners[0]);
        visited.insert(last_visited_node);
        let mut last_visited_node_location = Point2D { x: 1, y: 0 };
        let directions = [
            Point2D { x: 1, y: 0 },
            Point2D { x: 0, y: 1 },
            Point2D { x: -1, y: 0 },
            Point2D { x: 0, y: -1 },
        ];
        let mut direction_index = 0;
        while direction_index < 4 {
            let next_node_location = last_visited_node_location + directions[direction_index];
            if let Some(&next_node) =
                self.connections
                    .get(&last_visited_node)
                    .iter()
                    .find(|next_node_candidate| {
                        !visited.contains(next_node_candidate)
                            && !self.is_node_inner(**next_node_candidate)
                    })
            {
                if self.is_node_corner(next_node) {
                    direction_index += 1;
                }
                grid.insert(next_node_location, next_node);
                back_grid.insert(next_node, next_node_location);
                visited.insert(next_node);
                last_visited_node = next_node;
                last_visited_node_location = next_node_location;
            } else {
                break;
            }
        }

        (grid, back_grid)
    }

    fn fill_to_arbitrary_grid(&self) -> (HashMap<Point2D, usize>, HashMap<usize, Point2D>) {
        let (mut grid, mut back_grid) = self.fill_edges();
        let mut visited = back_grid.keys().cloned().collect::<HashSet<usize>>();
        while visited.len() < self.connections.len() {
            let to_visit =
                self.get_possible_inner_locations(&grid.keys().collect::<HashSet<&Point2D>>());
            for location in to_visit.iter() {
                if let Some(next_node) = self.find_next_node(&grid, location, 4) {
                    grid.insert(*location, next_node);
                    back_grid.insert(next_node, *location);
                    visited.insert(next_node);
                }
            }
        }

        (grid, back_grid)
    }

    fn get_corners(&self) -> Vec<usize> {
        self.connections
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(k, _)| *k)
            .collect::<Vec<usize>>()
    }

    fn calculate_day_a(&self) -> usize {
        let corners = self.get_corners();
        assert_eq!(
            corners.len(),
            4,
            "Making an assumption that the final result is a square"
        );
        let distances = corners
            .iter()
            .map(|corner| self.shortest_distances(&self.connections, *corner))
            .collect::<Vec<HashMap<usize, usize>>>();

        for key in self.connections.keys() {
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

    fn get_all_points_at_manhattan_distance(&self, manhattan_distance: usize) -> HashSet<Point2D> {
        (0..=manhattan_distance)
            .flat_map(|x| {
                [
                    Point2D {
                        x: x as isize,
                        y: manhattan_distance as isize - x as isize,
                    },
                    Point2D {
                        x: x as isize,
                        y: x as isize - manhattan_distance as isize,
                    },
                    Point2D {
                        x: -(x as isize),
                        y: manhattan_distance as isize - x as isize,
                    },
                    Point2D {
                        x: -(x as isize),
                        y: x as isize - manhattan_distance as isize,
                    },
                ]
            })
            .collect()
    }

    fn triangulate_new_position(
        &self,
        light_real_locations: &HashMap<usize, Point2D>,
        distances: &HashMap<usize, usize>,
    ) -> Point2D {
        // essentially we have points A, B and C with distances d_a, d_b, and d_c
        //
        // The "circle" (diamond with manhattan distance) that describes where our new point can be
        // is given by the formula:
        // (x - A.x).abs() + (y - A.y).abs() == d_a
        // (x - B.x).abs() + (y - B.y).abs() == d_b
        // (x - B.x).abs() + (y - B.y).abs() == d_c
        //
        // It should be possible to solve these simulatneous equations (assuming that the locations
        // are a real triangle, and not a line/dot) in order to find the values of X and Y, although
        // the abs condition does make it a little trickier to solve
        //
        // tbh it wouldn't be that many points to just manually collate and work out.
        println!("Our distances are {distances:?}");
        let all_points = light_real_locations
            .iter()
            .map(|(node, location)| {
                self.get_all_points_at_manhattan_distance(*distances.get(node).unwrap())
                    .into_iter()
                    .map(|manhattan_location| location + &manhattan_location)
                    .collect::<HashSet<Point2D>>()
            })
            .collect::<Vec<HashSet<Point2D>>>();
        println!("Prior to reducing we have the following points to check: {all_points:?}");
        let mut unique = all_points[0].clone();
        for next_set in all_points.iter().skip(1) {
            unique = unique
                .intersection(next_set)
                .cloned()
                .collect::<HashSet<Point2D>>();
        }

        unique = unique
            .into_iter()
            .filter(|candidate_point| {
                light_real_locations.keys().all(|light_id| {
                    candidate_point
                        .get_manhattan_distance(light_real_locations.get(light_id).unwrap())
                        == *distances.get(light_id).unwrap()
                })
            })
            .collect::<HashSet<Point2D>>();

        assert_eq!(unique.len(), 1, "expected only one entry in {unique:?}");

        unique.into_iter().next().unwrap()
    }

    fn calculate_day_b(
        &self,
        light_real_locations: &HashMap<usize, Point2D>,
        target: usize,
    ) -> Point2D {
        let (grid, back_grid) = self.fill_to_arbitrary_grid();
        // println!("Grid is {grid:?}");
        for light_id_to_check in light_real_locations.keys() {
            println!(
                "Light id {light_id_to_check} is at {:?} ({:?})",
                back_grid.get(light_id_to_check).unwrap(),
                light_real_locations.get(light_id_to_check).unwrap()
            );
        }
        let our_target_location = back_grid.get(&target).unwrap();
        println!("Light id {target} is at {:?}", our_target_location);
        let distances = light_real_locations
            .keys()
            .map(|light_id| {
                (
                    *light_id,
                    our_target_location.get_manhattan_distance(back_grid.get(light_id).unwrap()),
                )
            })
            .collect::<HashMap<usize, usize>>();
        self.triangulate_new_position(light_real_locations, &distances)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_calculate_day_a() {
        let day6 = Day6::new("data/test_data.txt").unwrap();
        let expected = 6;
        let actual = day6.calculate_day_a();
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
        let day6 = Day6::new("data/test_data.txt").unwrap();
        let input_hashmap = HashMap::from([
            (1, Point2D::from_usize(11, 20)),
            (2, Point2D::from_usize(10, 22)),
            (3, Point2D::from_usize(12, 20)),
        ]);
        let expected = Point2D { x: 12, y: 22 };
        let actual = day6.calculate_day_b(&input_hashmap, 7);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_real_input_calculate_day_a() {
        let day6 = Day6::new("data/input_data.txt").unwrap();
        let expected = 1298;
        let actual = day6.calculate_day_a();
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
        let day6 = Day6::new("data/input_data.txt").unwrap();
        let expected = Point2D { x: 0, y: 0 };
        let input_hashmap = HashMap::from([
            (1, Point2D::from_usize(47, 30)),
            (2, Point2D::from_usize(29, 59)),
            (3, Point2D::from_usize(56, 35)),
        ]);
        let actual = day6.calculate_day_b(&input_hashmap, 2026);
        assert_eq!(expected, actual);
    }
}

use core::fmt::Display;

use aoc_helpers::point2d::{Neighbours, Point2D};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub enum PcbTile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    CornerTopLeft,
    CornerTopRight,
    CornerBottomLeft,
    CornerBottomRight,
}

impl Display for PcbTile {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                PcbTile::Obstruction => "#",
                PcbTile::Damaged => " ",
                PcbTile::Vertical => "|",
                PcbTile::Horizontal => "-",
                PcbTile::CornerTopLeft => "F",
                PcbTile::CornerTopRight => "7",
                PcbTile::CornerBottomLeft => "L",
                PcbTile::CornerBottomRight => "J",
            }
        )
    }
}

impl PcbTile {
    pub fn PlaceableTiles() -> [PcbTile; 6] {
        [
            PcbTile::Vertical,
            PcbTile::Horizontal,
            PcbTile::CornerTopLeft,
            PcbTile::CornerTopRight,
            PcbTile::CornerBottomLeft,
            PcbTile::CornerBottomRight,
        ]
    }

    pub fn GetPcbTileForNeighbours(offset: &Point2D, neighbours: &[Point2D]) -> Option<PcbTile> {
        if neighbours.len() != 2 {
            None
        } else {
            PcbTile::PlaceableTiles().into_iter().find(|tile| {
                neighbours
                    .iter()
                    .all(|neighbour| tile.get_connected_neighbours(offset).contains(neighbour))
            })
        }
    }

    pub fn get_connected_neighbours(&self, offset: &Point2D) -> Vec<Point2D> {
        match self {
            PcbTile::Vertical => vec![Point2D { x: 0, y: -1 }, Point2D { x: 0, y: 1 }],
            PcbTile::Horizontal => vec![Point2D { x: -1, y: 0 }, Point2D { x: 1, y: 0 }],
            PcbTile::CornerTopLeft => vec![Point2D { x: 1, y: 0 }, Point2D { x: 0, y: 1 }],
            PcbTile::CornerTopRight => vec![Point2D { x: -1, y: 0 }, Point2D { x: 0, y: 1 }],
            PcbTile::CornerBottomLeft => vec![Point2D { x: 1, y: 0 }, Point2D { x: 0, y: -1 }],
            PcbTile::CornerBottomRight => vec![Point2D { x: -1, y: 0 }, Point2D { x: 0, y: -1 }],
            PcbTile::Damaged => Point2D { x: 0, y: 0 }.get_neighbours(),
            _ => vec![],
        }
        .into_iter()
        .map(|p| &p + offset)
        .collect()
    }

    pub fn get_score(&self) -> usize {
        match self {
            PcbTile::Vertical => 2,
            PcbTile::Horizontal => 3,
            PcbTile::CornerTopLeft => 5,
            PcbTile::CornerTopRight => 7,
            PcbTile::CornerBottomLeft => 11,
            PcbTile::CornerBottomRight => 13,
            _ => 0,
        }
    }
}

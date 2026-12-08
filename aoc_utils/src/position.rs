use std::ops::{Add, Sub};
use std::str::FromStr;

use crate::Direction;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    pub fn new(x: i32, y: i32) -> Self {
        Position { x, y }
    }

    pub fn get_adjacent(&self, direction: &Direction) -> Position {
        let (dx, dy) = direction.delta();
        Position {
            x: self.x + dx,
            y: self.y + dy,
        }
    }

    pub fn get_aligned_distance(&self, other: &Position) -> Option<usize> {
        if self.y == other.y {
            Some(self.x.abs_diff(other.x) as usize) // même ligne
        } else if self.x == other.x {
            Some(self.y.abs_diff(other.y) as usize) // même colonne
        } else {
            None
        }
    }

    pub fn get_distance(&self, other: &Position) -> usize {
        (self.x.abs_diff(other.x) + self.y.abs_diff(other.y)) as usize
    }

    pub fn get_vector(&self, other: &Position) -> Position {
        Position {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    pub fn get_rotatation_vector_ninety(&self) -> Position {
        Position {
            x: self.x * 0 + self.y * 1,
            y: self.x * -1 + self.y * 0,
        }
    }

    pub fn get_added_vector(&self, vector: Position) -> Position {
        Position {
            x: self.x + vector.x,
            y: self.y + vector.y,
        }
    }
}

impl Add for Position {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Position {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl FromStr for Position {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(',').collect();
        if parts.len() != 2 {
            return Err(format!("Invalid position string: {}", s));
        }
        let x = parts[0].trim().parse::<i32>().map_err(|e| e.to_string())?;
        let y = parts[1].trim().parse::<i32>().map_err(|e| e.to_string())?;
        Ok(Position { x, y })
    }
}

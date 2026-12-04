use std::{ collections::HashSet, str::FromStr };
use itertools::Itertools;

use aoc_utils::{ Grid, Position };

pub fn part1(input: &str) -> usize {
    let grid: Grid = Grid::from_str(input).expect("Working Grid");
    let corner_set: HashSet<Position> = grid.data
        .iter()
        .enumerate()
        .filter_map(|(index, &c)| {
            let pos = grid.get_position_index(index);
            if c == '#' {
                Some(pos)
            } else {
                None
            }
        })
        .collect();
    println!("{}", grid);
    let mut sum_squares: usize = 0;
    for corners_pair in corner_set.iter().array_combinations::<2>() {
        let corner_1 = corners_pair[0];
        let corner_2 = corners_pair[1];
        if corner_1.y != corner_2.y {
            continue;
        }
        if let Some(dist) = corner_1.get_aligned_distance(&corner_2) {
            let below_1 = Position { x: corner_1.x, y: corner_1.y + (dist as i32) };
            let below_2 = Position { x: corner_2.x, y: corner_2.y + (dist as i32) };

            if corner_set.contains(&below_1) && corner_set.contains(&below_2) {
                sum_squares += 1;
            }
        }
    }

    sum_squares
}

pub fn part2(input: &str) -> usize {
    let grid: Grid = Grid::from_str(input).expect("Working Grid");
    let corner_set: HashSet<Position> = grid.data
        .iter()
        .enumerate()
        .filter_map(|(index, &c)| {
            let pos = grid.get_position_index(index);
            if c == '#' {
                Some(pos)
            } else {
                None
            }
        })
        .collect();
    let trees: Vec<Position> = grid.data
        .iter()
        .enumerate()
        .filter_map(|(index, &c)| {
            let pos = grid.get_position_index(index);
            if c == '#' {
                Some(pos)
            } else {
                None
            }
        })
        .collect();
    println!("{}", grid);
    let mut sum_squares: usize = 0;
    for corners_pair in trees.iter().array_combinations::<2>() {
        let corner_1 = corners_pair[0];
        let corner_2 = corners_pair[1];
        let angle_ninety = corner_1.get_vector(corner_2).get_rotatation_vector_ninety();

        let ninety_1 = corner_1.get_added_vector(angle_ninety);
        let ninety_2 = corner_2.get_added_vector(angle_ninety);

        if corner_set.contains(&ninety_1) && corner_set.contains(&ninety_2) {
            sum_squares += 1;
        }
    }

    sum_squares / 2
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input = r#"
#...#
.....
.....
.....
#...#
"#.trim();
        let result = part1(input);
        assert_eq!(result, 1);
    }

    #[test]
    fn test_part1_example2() {
        let input = r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#.trim();
        let result = part1(input);
        assert_eq!(result, 5);
    }

    #[test]
    fn test_part2_example1() {
        let input = r#"
....#..
.......
#......
.......
......#
.......
..#....
"#.trim();
        let result = part2(input);
        assert_eq!(result, 1);
    }

    #[test]
    fn test_part2_example2() {
        let input = r#"
#...#
.....
.....
.....
#...#
"#.trim();
        let result = part2(input);
        assert_eq!(result, 1);
    }
}

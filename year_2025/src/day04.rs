use aoc_utils::Grid;
use std::str::FromStr;

const ROLL_CHAR: char = '@';

pub fn part1(input: &str) -> usize {
    let grid = Grid::from_str(input).unwrap();
    grid.data
        .iter()
        .enumerate()
        .filter(|&(ref i, &c)| {
            if c != ROLL_CHAR {
                return false;
            }
            let pos = grid.get_position_index(*i);
            let neighbors = grid.check_all_directions(&pos);
            neighbors.iter().filter(|&c| c == &ROLL_CHAR).count() < 4
        })
        .count()
}

pub fn part2(input: &str) -> usize {
    let mut grid = Grid::from_str(input).unwrap();
    let mut sum = 0;
    loop {
        let indices_to_remove: Vec<usize> = grid
            .data
            .iter()
            .enumerate()
            .filter(|&(ref i, &c)| {
                if c != ROLL_CHAR {
                    return false;
                }
                let pos = grid.get_position_index(*i);
                let neighbors = grid.check_all_directions(&pos);
                neighbors.iter().filter(|&c| c == &ROLL_CHAR).count() < 4
            })
            .map(|(i, _)| i)
            .collect();

        for i in &indices_to_remove {
            let pos = grid.get_position_index(*i);
            grid.set(&pos, '.');
        }

        let removed_count = indices_to_remove.len();
        if removed_count == 0 {
            break;
        }
        sum += removed_count;
    }
    sum
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input = r#"
@.@
.@.
@.@
"#
        .trim();
        let result = part1(input);
        assert_eq!(result, 4);
    }

    #[test]
    fn test_part1_example2() {
        let input = r#"
@@@
@@@
@@@
"#
        .trim();
        let result = part1(input);
        assert_eq!(result, 4);
    }

    #[test]
    fn test_part2_example1() {
        let input = r#"
part2
test
input
"#
        .trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_part2_example2() {
        let input = r#"
another
part2
case
"#
        .trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_part2_edge_case() {
        let input = r#"
edge
case
test
"#
        .trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }
}

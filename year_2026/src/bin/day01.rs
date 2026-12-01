use std::{ collections::HashMap, time::Duration };
use progress_timer::time_function;

fn part1(input: &str) -> usize {
    let list: Vec<usize> = input
        .trim()
        .lines()
        .map(|str| str.parse::<usize>().expect("Should be a number"))
        .collect();
    //println!("{:?}", list);
    let mut biggest: HashMap<usize, usize> = HashMap::new();

    for nb in list.into_iter() {
        biggest
            .entry(nb)
            .and_modify(|sum| {
                *sum += 1;
            })
            .or_insert(0);
    }
    let mut mappy: Vec<(usize, usize)> = biggest.into_iter().collect();
    mappy.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));
    let max_three: Vec<usize> = mappy
        .iter()
        .rev()
        .take(3)
        .map(|(k, _)| *k)
        .collect();

    max_three.iter().product()
}

fn part2(input: &str) -> usize {
    let list: Vec<usize> = input
        .trim()
        .lines()
        .map(|str| str.parse::<usize>().expect("Should be a number"))
        .collect();
    //println!("{:?}", list);
    let mut biggest: HashMap<usize, usize> = HashMap::new();

    for nb in list.into_iter() {
        biggest
            .entry(nb)
            .and_modify(|sum| {
                *sum += 1;
            })
            .or_insert(0);
    }
    let mut mappy: Vec<(usize, usize)> = biggest.into_iter().collect();
    mappy.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));
    let max_three: Vec<usize> = mappy
        .iter()
        .take(3)
        .map(|(k, _)| *k)
        .collect();

    max_three.iter().product()
}

fn main() {
    let is_test = false;
    let input = aoc_utils::get_input_for_day(is_test);
    let result_part_1 = time_function(
        "Part 1",
        Duration::from_secs(5),
        Duration::from_millis(100),
        || part1(&input)
    );
    println!("Part 1: {}", result_part_1);

    let result_part_2 = time_function(
        "Part 2",
        Duration::from_secs(5),
        Duration::from_millis(100),
        || part2(&input)
    );
    println!("Part 2: {}", result_part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input = r#"
2
3
4
"#.trim();
        let result = part1(input);
        assert_eq!(result, 2 * 3 * 4);
    }

    #[test]
    fn test_part1_example2() {
        let input = r#"
2
2
2
"#.trim();
        let result = part1(input);
        assert_eq!(result, 2);
    }

    #[test]
    fn test_part2_example1() {
        let input = r#"
part2
test
input
"#.trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_part2_example2() {
        let input = r#"
another
part2
case
"#.trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_part2_edge_case() {
        let input = r#"
edge
case
test
"#.trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }
}

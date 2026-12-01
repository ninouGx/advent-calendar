use fancy_regex::Regex;
use rayon::prelude::*;
use std::{sync::OnceLock };

static RE_REPEAT_SEVERAL: OnceLock<Regex> = OnceLock::new();

fn get_regex() -> &'static Regex {
    RE_REPEAT_SEVERAL.get_or_init(|| Regex::new(r"^(.+?)\1+$").unwrap())
}

fn is_sequence_repeated(s: &str) -> bool {
    let len = s.len();
    if len % 2 != 0 {
        return false;
    }
    let half = len / 2;
    &s[0..half] == &s[half..len]
}

fn is_sequence_repeated_several(s: &str) -> bool {
    get_regex().is_match(s).unwrap_or(false)
}

fn parse_range(range: &str) -> (usize, usize) {
    let mut parts = range.split('-');
    let start: usize = parts.next().unwrap().parse().unwrap();
    let end: usize = parts.next().unwrap().parse().unwrap();
    (start, end)
}

pub fn part1(input: &str) -> usize {
    let ranges: Vec<(usize, usize)> = input.trim().split(',').map(parse_range).collect();

    ranges
        .into_par_iter()
        .flat_map(|(start, end)| start..=end)
        .filter(|num| is_sequence_repeated(&num.to_string()))
        .sum::<usize>()
}

pub fn part2(input: &str) -> usize {
    let ranges: Vec<(usize, usize)> = input.trim().split(',').map(parse_range).collect();

    ranges
        .into_par_iter()
        .flat_map(|(start, end)| start..=end)
        .filter(|num| is_sequence_repeated_several(&num.to_string()))
        .sum::<usize>()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input = r#"
test
input
here
"#
        .trim();
        let result = part1(input);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_part1_example2() {
        let input = r#"
another
test
case
"#
        .trim();
        let result = part1(input);
        assert_eq!(result, 0);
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
95-115
"#
        .trim();
        let result = part2(input);
        assert_eq!(result, 99 + 111);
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

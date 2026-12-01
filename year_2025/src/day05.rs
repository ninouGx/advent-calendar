
struct Range {
    start: usize,
    end: usize,
}

impl Range {
    fn contains(&self, nb: usize) -> bool {
        nb >= self.start && nb <= self.end
    }

    fn is_overlapping(&self, other: &Range) -> bool {
        self.start <= other.end && other.start <= self.end
    }

    fn is_adjacent_or_overlapping(&self, other: &Range) -> bool {
        self.end + 1 >= other.start && other.end + 1 >= self.start
    }

    fn merge(&self, other: &Range) -> Range {
        Range {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    fn size(&self) -> usize {
        self.end - self.start + 1
    }
}

fn parse_range(range: &str) -> Range {
    let mut parts = range.split('-');
    let start: usize = parts.next().unwrap().parse().unwrap();
    let end: usize = parts.next().unwrap().parse().unwrap();
    Range { start, end }
}

pub fn part1(input: &str) -> usize {
    let ranges = input
        .split("\n\n")
        .next()
        .unwrap()
        .lines()
        .map(parse_range)
        .collect::<Vec<Range>>();

    input
        .split("\n\n")
        .nth(1)
        .unwrap()
        .lines()
        .into_iter()
        .map(|nb| nb.parse::<usize>().unwrap())
        .filter(|&nb| ranges.iter().any(|range| range.contains(nb)))
        .count()
}

pub fn part2(input: &str) -> usize {
    let mut ranges: Vec<Range> = input
        .split("\n\n")
        .next()
        .unwrap()
        .lines()
        .map(parse_range)
        .collect();

    ranges.sort_by_key(|r| (r.start, r.end));

    ranges
        .into_iter()
        .fold(Vec::new(), |mut acc: Vec<Range>, range| {
            match acc.last_mut() {
                Some(last) if last.is_adjacent_or_overlapping(&range) => {
                    *last = last.merge(&range);
                }
                _ => acc.push(range),
            }
            acc
        })
        .into_iter()
        .map(|r| r.size())
        .sum()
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

pub fn part1(input: &str) -> usize {
    let _ = input;
    todo!()
}

pub fn part2(input: &str) -> usize {
    let _ = input;
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input = r#"
paste
input
here
"#
        .trim();
        let result = part1(input);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_part2_example1() {
        let input = r#"
paste
input
here
"#
        .trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }
}

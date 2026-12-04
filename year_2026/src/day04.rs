//r o y g b v and joker for ?
pub fn part1(input: &str) -> usize {
    let mut tot: usize = 0;
    for l in input.lines() {
        let chars: Vec<char> = l.chars().collect();

        let mut min_window = 1;
        'retry: loop {
            let mut used_index: Vec<char> = vec![' ';min_window];
            for (index, &c) in chars.iter().enumerate() {
                if c == '?' {
                    continue;
                }

                let win_index = index % min_window;

                if used_index.get(win_index) != Some(&' ') && used_index.get(win_index) != Some(&c) {
                    min_window += 1;
                    continue 'retry;
                }
                used_index[win_index] = c;
            }

            tot += min_window;
            break;
        }
    }
    tot
}

pub fn part2(input: &str) -> usize {
    part1(&input.replace("\n", ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input = r#"
?b?grg?v
???
"#.trim();
        let result = part1(input);
        assert_eq!(result, 6);
    }

    #[test]
    fn test_part2_example1() {
        let input = r#"
paste
input
here
"#.trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }
}

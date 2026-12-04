use std::collections::HashMap;

//r o y g b v and joker for ?
pub fn part1(input: &str) -> usize {
    let mut tot: usize = 0;
    for l in input.lines() {
        let chars: Vec<char> = l.chars().collect();
        /*let temp_set: HashSet<char> = l
            .chars()
            .filter(|&c| c != '?')
            .collect();
        let mut min_window = temp_set.len();
        if min_window == 0 {
            tot += 1;
            continue;
        }*/
        let mut min_window = 1;
        'retry: loop {
            let mut used_index: HashMap<usize, char> = HashMap::new();
            for (index, c) in chars.iter().enumerate() {
                if *c == '?' {
                    continue;
                }
                let win_index = index % min_window;
                if used_index.contains_key(&win_index) && used_index.get(&win_index) != Some(c) {
                    min_window += 1;
                    continue 'retry;
                }
                used_index.insert(win_index, *c);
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

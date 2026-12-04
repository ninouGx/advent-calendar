use std::collections::HashMap;
const INSTRUCT_SIZE: isize = 6;
fn get_index(color: char) -> isize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("wrong char"),
    }
}

fn get_furthest_dist(pos: isize, map: &HashMap<isize, isize>) -> Option<(isize, isize)> {
    map.keys()
        .map(|&k| {
            let mut diff = (k - pos).rem_euclid(INSTRUCT_SIZE);
            if k == pos {
                diff += 6;
            }
            (k, diff)
        })
        .max_by(|pair_1, pair_2| pair_1.1.cmp(&pair_2.1))
}

pub fn part1(input: &str) -> usize {
    let instructions: Vec<isize> = input
        .trim()
        .chars()
        .map(|c| get_index(c))
        .collect();

    let mut cur_position: isize = 0; //Start at RED 'r'
    let mut tot_dist: isize = 0;
    for target in instructions {
        tot_dist += (target - cur_position).rem_euclid(INSTRUCT_SIZE);
        if cur_position == target {
            tot_dist += INSTRUCT_SIZE;
        }
        cur_position = target;
    }
    tot_dist as usize
}

pub fn part2(input: &str) -> usize {
    let mut instruct_map: HashMap<isize, isize> = HashMap::new();
    input
        .trim()
        .chars()
        .for_each(|c| {
            *instruct_map.entry(get_index(c)).or_insert(0) += 1;
        });
    let mut cur_pos: isize = 0;
    let mut tot_dist: isize = 0;
    while !instruct_map.is_empty() {
        if let Some(result) = get_furthest_dist(cur_pos, &instruct_map) {
            let find_key = result.0;
            cur_pos = find_key;
            tot_dist += result.1;
            instruct_map.entry(find_key).and_modify(|r| {
                *r -= 1;
            });
            if instruct_map[&find_key] == 0 {
                instruct_map.remove_entry(&find_key);
            }
        }
    }
    tot_dist as usize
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
"#.trim();
        let result = part1(input);
        assert_eq!(result, 0);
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

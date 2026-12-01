use std::{ collections::HashMap, str::FromStr };

#[derive(Debug)]
struct Race {
    time: usize,
    record: usize,
}

impl Race {
    fn list_result(&self) -> HashMap<usize, usize> {
        let mut result: HashMap<usize, usize> = HashMap::new();
        for push_time in 1..self.time {
            let distance = push_time * (self.time - push_time);
            result.insert(push_time, distance);
        }
        result
    }

    fn solve(&self) -> usize {
        let results = self.list_result();
        results
            .iter()
            .filter(|&(_, &dist)| dist > self.record)
            .count()
    }

    fn from_str_part_2(s: &str) -> Self {
        let mut lines = s.lines();
        let time: usize = lines
            .next()
            .map(|l| {
                l.replace("Time:", "").trim().replace(" ", "").parse::<usize>().expect("NBBB")
            })
            .expect("C'est good");
        let record = lines
            .next()
            .map(|l| {
                l.replace("Distance:", "")
                    .trim()
                    .replace(" ", "")
                    .parse::<usize>()
                    .expect("Number pls")
            })
            .expect("godd");

        Race { time, record }
    }
}

#[derive(Debug)]
struct Races {
    elems: Vec<Race>,
}

impl FromStr for Races {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let times: Vec<usize> = lines
            .next()
            .map(|l| {
                let nbs: Vec<usize> = l
                    .split_whitespace()
                    .filter_map(|elem| elem.parse::<usize>().ok())
                    .collect();
                nbs
            })
            .expect("Times");
        let records: Vec<usize> = lines
            .next()
            .map(|l| {
                let nbs: Vec<usize> = l
                    .split_whitespace()
                    .filter_map(|elem| elem.parse::<usize>().ok())
                    .collect();
                nbs
            })
            .expect("Records");
        let mut races: Races = Races { elems: Vec::new() };
        for (t, r) in times.into_iter().zip(records) {
            races.elems.push(Race { time: t, record: r });
        }
        Ok(races)
    }
}

pub fn part1(input: &str) -> usize {
    let races = Races::from_str(input).expect("Theres is racesss");
    //println!("{:?}", races);
    races.elems
        .iter()
        .map(|race| { race.solve() })
        .product()
}

pub fn part2(input: &str) -> usize {
    let race = Race::from_str_part_2(input);
    race.solve()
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

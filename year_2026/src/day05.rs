use std::{ collections::HashSet, iter::repeat_n, str::FromStr };

use itertools::Itertools;

#[derive(Clone, Debug)]
enum ButtonType {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Transform(usize, usize),
    Octal,
    Backspace,
}

impl FromStr for ButtonType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains('*') {
            Ok(ButtonType::Multiply(s.replace('*', "").parse::<usize>().expect("A Number")))
        } else if s.contains('/') {
            Ok(ButtonType::Divide(s.replace('/', "").parse::<usize>().expect("A Number")))
        } else if s.contains("->") {
            let nbs: Vec<usize> = s
                .split("->")
                .map(|c| c.parse::<usize>().expect("2 Numbers"))
                .collect();
            Ok(ButtonType::Transform(nbs[0], nbs[1]))
        } else if s.contains("oct") {
            Ok(ButtonType::Octal)
        } else if s.contains("bksp") {
            Ok(ButtonType::Backspace)
        } else {
            Ok(ButtonType::Number(s.parse::<usize>().expect("One Number")))
        }
    }
}

impl ButtonType {
    fn get_result(&self, nb: usize) -> usize {
        match self {
            ButtonType::Number(x) => { nb * 10 + x }
            ButtonType::Multiply(x) => nb * x,
            ButtonType::Divide(x) => (nb / x) as usize,
            ButtonType::Transform(x, y) =>
                nb.to_string().replace(&x.to_string(), &y.to_string()).parse().expect("replace it"),
            ButtonType::Octal => format!("{nb:o}").parse().expect("stp octal marche"),
            ButtonType::Backspace => (nb / 10) as usize,
        }
    }
    fn get_result_2(&self, nb: usize) -> usize {
        let result = self.get_result(nb);
        if result > 9999 {
            nb
        } else {
            result
        }
    }
}

#[derive(Debug)]
struct Combination {
    elems: Vec<ButtonType>,
    sum: usize,
}

impl Combination {
    fn new(buttons: Vec<ButtonType>) -> Self {
        Combination { elems: buttons, sum: 0 }
    }

    fn compute(&mut self) {
        self.elems.iter().for_each(|but_t| {
            self.sum = but_t.get_result(self.sum);
        });
    }
}

pub fn part1(input: &str) -> usize {
    let buttons: Vec<ButtonType> = input
        .trim()
        .replace("[", "")
        .replace("]", "")
        .split_ascii_whitespace()
        .map(|button| ButtonType::from_str(button).expect("plsss"))
        .collect();
    let mut set: HashSet<usize> = HashSet::new();
    let _list: Vec<Combination> = buttons
        .iter()
        .powerset()
        .filter(|l| l.len() <= 3)
        .flat_map(|pow_set| {
            let len = pow_set.len();
            repeat_n(pow_set, len).multi_cartesian_product().collect::<Vec<_>>()
        })
        .map(|list| {
            let mut comb = Combination::new(list.into_iter().cloned().collect());
            comb.compute();
            set.insert(comb.sum);
            comb
        })
        .collect();
    set.iter().sum()
}

pub fn part2(input: &str) -> usize {
    let buttons: Vec<ButtonType> = input
        .trim()
        .replace("[", "")
        .replace("]", "")
        .split_ascii_whitespace()
        .map(|button| ButtonType::from_str(button).expect("plsss"))
        .collect();
    let mut states: Vec<usize> = vec![0];
    let mut set: HashSet<usize> = HashSet::new();
    set.insert(0);

    while let Some(cur_state) = states.pop() {
        for button in buttons.iter() {
            let new_state = button.get_result_2(cur_state);
            if set.insert(new_state) {
                states.push(new_state);
            }
        }
    }

    set.iter().sum()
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

use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Rules {
    Normal,
    Jokers,
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy, Debug)]
enum CardType {
    Ace = 14,
    King = 13,
    Queen = 12,
    Jack = 11,
    Ten = 10,
    Nine = 9,
    Eight = 8,
    Seven = 7,
    Six = 6,
    Five = 5,
    Four = 4,
    Three = 3,
    Two = 2,
    Joker = 0,
}

impl CardType {
    fn from_str(c: char, rule: Rules) -> CardType {
        let card: CardType = match c {
            'A' => CardType::Ace,
            'K' => CardType::King,
            'Q' => CardType::Queen,
            'J' =>
                match rule {
                    Rules::Normal => CardType::Jack,
                    Rules::Jokers => CardType::Joker,
                }
            'T' => CardType::Ten,
            '9' => CardType::Nine,
            '8' => CardType::Eight,
            '7' => CardType::Seven,
            '6' => CardType::Six,
            '5' => CardType::Five,
            '4' => CardType::Four,
            '3' => CardType::Three,
            '2' => CardType::Two,
            _ => Err(()).expect("no error"),
        };
        card
    }
}

#[derive(Debug)]
struct Hand {
    cards: [CardType; 5],
    bid: usize,
    level: HandLevel,
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
enum HandLevel {
    FiveOfAKind = 7,
    FourOfAKind = 6,
    FullHouse = 5,
    ThreeOfAKind = 4,
    TwoPair = 3,
    Pair = 2,
    HighCard = 1,
}

impl Hand {
    fn gather_cards(cards: [CardType; 5]) -> HashMap<CardType, usize> {
        let mut hand_map: HashMap<CardType, usize> = HashMap::new();
        for card in cards {
            *hand_map.entry(card).or_insert(0) += 1;
        }
        hand_map
    }
    fn calc_level(cards: [CardType; 5], rule: Rules) -> HandLevel {
        match rule {
            Rules::Normal => Hand::calc_level_1(Hand::gather_cards(cards)),
            Rules::Jokers => Hand::calc_level_2(Hand::gather_cards(cards)),
        }
    }
    fn calc_level_1(hand_map: HashMap<CardType, usize>) -> HandLevel {
        let level: HandLevel;
        if hand_map.len() == 1 {
            level = HandLevel::FiveOfAKind;
        } else if hand_map.values().any(|&v| v == 4) {
            level = HandLevel::FourOfAKind;
        } else if hand_map.values().any(|&v| v == 3) && hand_map.values().any(|&v| v == 2) {
            level = HandLevel::FullHouse;
        } else if hand_map.values().any(|&v| v == 3) {
            level = HandLevel::ThreeOfAKind;
        } else if
            hand_map
                .values()
                .filter(|&&v| v == 2)
                .count() == 2
        {
            level = HandLevel::TwoPair;
        } else if hand_map.values().any(|&v| v == 2) {
            level = HandLevel::Pair;
        } else {
            level = HandLevel::HighCard;
        }
        level
    }

    fn calc_level_2(mut hand_map: HashMap<CardType, usize>) -> HandLevel {
        let level: HandLevel;
        let nb_jokers = match hand_map.get(&CardType::Joker) {
            Some(&v) => v,
            None => 0,
        };
        hand_map.remove(&CardType::Joker);
        let level_no_jokers = Hand::calc_level_1(hand_map);

        if
            nb_jokers >= 4 ||
            (nb_jokers == 3 && level_no_jokers == HandLevel::Pair) ||
            (nb_jokers == 2 && level_no_jokers == HandLevel::ThreeOfAKind) ||
            (nb_jokers == 1 && level_no_jokers == HandLevel::FourOfAKind)
        {
            level = HandLevel::FiveOfAKind;
        } else if
            (nb_jokers == 3 && level_no_jokers == HandLevel::HighCard) ||
            (nb_jokers == 2 && level_no_jokers == HandLevel::Pair) ||
            (nb_jokers == 1 && level_no_jokers == HandLevel::ThreeOfAKind)
        {
            level = HandLevel::FourOfAKind;
        } else if nb_jokers == 1 && level_no_jokers == HandLevel::TwoPair {
            level = HandLevel::FullHouse;
        } else if
            (nb_jokers == 2 && level_no_jokers == HandLevel::HighCard) ||
            (nb_jokers == 1 && level_no_jokers == HandLevel::Pair)
        {
            level = HandLevel::ThreeOfAKind;
        } else if nb_jokers == 1 && level_no_jokers == HandLevel::HighCard {
            level = HandLevel::Pair;
        } else {
            level = level_no_jokers;
        }
        level
    }

    fn parse(s: &str, rule: Rules) -> Result<Self, String> {
        let mut line = s.split_whitespace();
        let v: Vec<CardType> = line
            .next()
            .map(|text| {
                text.chars()
                    .map(|c| CardType::from_str(c, rule))
                    .collect()
            })
            .expect("CARDS");
        let cards: [CardType; 5] = v.try_into().expect("5 Cartes");
        let bid: usize = line
            .next()
            .map(|str| str.parse::<usize>().expect("NB"))
            .expect("le bid");
        let level = Hand::calc_level(cards, rule);
        Ok(Hand { cards, bid, level })
    }
}

impl Ord for Hand {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.level.cmp(&other.level).then_with(|| self.cards.cmp(&other.cards))
    }
}

impl PartialOrd for Hand {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Hand {
    fn eq(&self, other: &Self) -> bool {
        self.cards == other.cards && self.level == other.level
    }
}

impl Eq for Hand {}

pub fn part1(input: &str) -> usize {
    let mut hands: Vec<Hand> = input
        .lines()
        .map(|line| Hand::parse(line, Rules::Normal).expect("bonne main"))
        .collect();
    hands.sort();
    hands
        .iter()
        .enumerate()
        .map(|(index, hand)| (index + 1) * hand.bid)
        .sum()
}

pub fn part2(input: &str) -> usize {
    let mut hands: Vec<Hand> = input
        .lines()
        .map(|line| Hand::parse(line, Rules::Jokers).expect("bonne main"))
        .collect();
    hands.sort();
    hands
        .iter()
        .enumerate()
        .map(|(index, hand)| (index + 1) * hand.bid)
        .sum()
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
JJJJJ 1
AAAAA 300
KKKKJ 20
"#.trim();
        let result = part2(input);
        assert_eq!(result, 1 * 1 + 2 * 20 + 3 * 300);
    }
}

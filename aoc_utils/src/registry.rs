//! The list of solved days that a year crate exposes to the `aoc` runner.

/// A solver takes the puzzle input and returns the answer as text.
pub type Solver = fn(&str) -> String;

pub struct Day {
    pub number: u8,
    pub part1: Solver,
    pub part2: Solver,
}

impl Day {
    #[must_use]
    pub fn part(&self, part: u8) -> Solver {
        if part == 1 { self.part1 } else { self.part2 }
    }
}

pub struct Year {
    pub number: u16,
    /// Root of the year crate. It holds `inputs/`, `examples/` and `answers.toml`.
    pub dir: &'static str,
    pub days: &'static [Day],
}

/// Returns the number at the end of `name`, e.g. `day07` gives 7 and `year_2025` gives 2025.
///
/// # Panics
///
/// Panics when `name` does not end with a digit. In a `const` this is a compile error.
#[must_use]
pub const fn trailing_number(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let mut start = bytes.len();
    while start > 0 && bytes[start - 1].is_ascii_digit() {
        start -= 1;
    }
    assert!(start < bytes.len(), "name must end with a number");
    let mut value = 0;
    let mut i = start;
    while i < bytes.len() {
        value = value * 10 + ((bytes[i] - b'0') as u32);
        i += 1;
    }
    value
}

/// Declares the day modules of a year crate and builds its `YEAR` constant.
///
/// Each module must expose `part1(&str)` and `part2(&str)`, which return any `Display` type.
#[macro_export]
macro_rules! year {
    ($($day:ident),* $(,)?) => {
        $(pub mod $day;)*

        pub const YEAR: $crate::Year = $crate::Year {
            number: $crate::trailing_number(env!("CARGO_PKG_NAME")) as u16,
            dir: env!("CARGO_MANIFEST_DIR"),
            days: &[$(
                $crate::Day {
                    number: $crate::trailing_number(stringify!($day)) as u8,
                    part1: |input| $day::part1(input).to_string(),
                    part2: |input| $day::part2(input).to_string(),
                }
            ),*],
        };
    };
}

#[cfg(test)]
mod tests {
    use super::trailing_number;

    #[test]
    fn trailing_number_reads_suffix() {
        assert_eq!(trailing_number("day07"), 7);
        assert_eq!(trailing_number("day25"), 25);
        assert_eq!(trailing_number("year_2025"), 2025);
    }
}

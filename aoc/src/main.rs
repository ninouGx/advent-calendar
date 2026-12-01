//! Runs Advent of Code solutions and checks them against `answers.toml`.
//!
//! `cargo aoc [-e] [year] [day] [part]`. A missing part runs both parts,
//! a missing day runs the whole year, a missing year runs every year.

mod years;

use std::fs;
use std::io::IsTerminal;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use aoc_utils::{Day, Year};
use clap::Parser;
use progress_timer::{format_duration, measure};

use years::YEARS;

const PROGRESS_AFTER: Duration = Duration::from_secs(1);
const PROGRESS_EVERY: Duration = Duration::from_millis(100);

#[derive(Parser)]
#[command(about = "Run Advent of Code solutions", version)]
struct Cli {
    /// Use the example input from the puzzle page instead of your real input.
    #[arg(short, long)]
    example: bool,
    /// Year to run. Runs every year when omitted.
    year: Option<u16>,
    /// Day to run. Runs the whole year when omitted.
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: Option<u8>,
    /// Part to run. Runs both parts when omitted.
    #[arg(value_parser = clap::value_parser!(u8).range(1..=2))]
    part: Option<u8>,
}

/// What a run of one part gives, compared with the expected answer.
enum Outcome {
    Correct,
    Wrong,
    Unchecked,
    Failed,
}

#[derive(Default)]
struct Summary {
    correct: usize,
    wrong: usize,
    unchecked: usize,
    failed: usize,
    total_time: Duration,
}

impl Summary {
    fn add(&mut self, outcome: &Outcome) {
        match outcome {
            Outcome::Correct => {
                self.correct += 1;
            }
            Outcome::Wrong => {
                self.wrong += 1;
            }
            Outcome::Unchecked => {
                self.unchecked += 1;
            }
            Outcome::Failed => {
                self.failed += 1;
            }
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let style = Style::detect();

    let years: Vec<&Year> = YEARS
        .iter()
        .filter(|year| cli.year.is_none_or(|wanted| year.number == wanted))
        .collect();
    if years.is_empty() {
        let known: Vec<String> = YEARS.iter().map(|year| year.number.to_string()).collect();
        eprintln!(
            "No solutions for year {}. Known years: {}",
            cli.year.unwrap_or(0),
            known.join(", ")
        );
        return ExitCode::FAILURE;
    }

    let mut summary = Summary::default();
    for year in years {
        let days: Vec<&Day> = year
            .days
            .iter()
            .filter(|day| cli.day.is_none_or(|wanted| day.number == wanted))
            .collect();
        if days.is_empty() {
            eprintln!(
                "No solution for {} day {}.",
                year.number,
                cli.day.unwrap_or(0)
            );
            return ExitCode::FAILURE;
        }
        let answers = load_answers(year);
        for day in days {
            for part in [1, 2]
                .into_iter()
                .filter(|part| cli.part.is_none_or(|wanted| *part == wanted))
            {
                run_part(year, day, part, cli.example, &answers, &style, &mut summary);
            }
        }
    }

    println!(
        "\n{} correct, {} wrong, {} failed, {} unchecked, total {}",
        summary.correct,
        summary.wrong,
        summary.failed,
        summary.unchecked,
        format_duration(summary.total_time)
    );
    if summary.wrong + summary.failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn run_part(
    year: &Year,
    day: &Day,
    part: u8,
    example: bool,
    answers: &toml::Table,
    style: &Style,
    summary: &mut Summary,
) {
    let label = format!("{} day {:02} part {part}", year.number, day.number);
    let path = input_path(year, day.number, part, example);
    let input = match fs::read_to_string(&path) {
        Ok(text) if !text.trim().is_empty() => text,
        _ => {
            println!(
                "{label}  {}",
                style.dim(&format!("no input at {}", path.display()))
            );
            summary.add(&Outcome::Unchecked);
            return;
        }
    };

    let solver = day.part(part);
    let (result, elapsed) = measure(&label, PROGRESS_AFTER, PROGRESS_EVERY, || {
        panic::catch_unwind(AssertUnwindSafe(|| solver(&input)))
    });
    summary.total_time += elapsed;

    let time = format_duration(elapsed);
    let (outcome, line) = match result {
        Err(_) => (
            Outcome::Failed,
            format!("{:<20} {time:>10}  {}", "", style.red("✗ panicked")),
        ),
        Ok(answer) => match expected_answer(answers, day.number, part, example) {
            None => (Outcome::Unchecked, format!("{answer:<20} {time:>10}")),
            Some(expected) if expected == answer => (
                Outcome::Correct,
                format!("{answer:<20} {time:>10}  {}", style.green("✓")),
            ),
            Some(expected) => {
                let mark = style.red(&format!("✗ expected {expected}"));
                (Outcome::Wrong, format!("{answer:<20} {time:>10}  {mark}"))
            }
        },
    };
    summary.add(&outcome);
    println!("{label}  {line}");
}

/// Real input: `inputs/dayNN.txt`. Example: `examples/dayNN.txt`, or
/// `examples/dayNN_part2.txt` for part 2 when the puzzle gives a second example.
fn input_path(year: &Year, day: u8, part: u8, example: bool) -> PathBuf {
    let dir = Path::new(year.dir);
    if !example {
        return dir.join(format!("inputs/day{day:02}.txt"));
    }
    let part2 = dir.join(format!("examples/day{day:02}_part2.txt"));
    if part == 2 && part2.exists() {
        part2
    } else {
        dir.join(format!("examples/day{day:02}.txt"))
    }
}

fn load_answers(year: &Year) -> toml::Table {
    let path = Path::new(year.dir).join("answers.toml");
    let Ok(text) = fs::read_to_string(&path) else {
        return toml::Table::new();
    };
    text.parse().unwrap_or_else(|error| {
        eprintln!("Ignoring {}: {error}", path.display());
        toml::Table::new()
    })
}

/// Reads `[dayNN] partN = …` for the real input, or `exampleN = …` for the example.
fn expected_answer(answers: &toml::Table, day: u8, part: u8, example: bool) -> Option<String> {
    let key = if example {
        format!("example{part}")
    } else {
        format!("part{part}")
    };
    match answers.get(&format!("day{day:02}"))?.get(&key)? {
        toml::Value::String(text) => Some(text.clone()),
        value => Some(value.to_string()),
    }
}

/// ANSI colors when stdout is a terminal, plain text otherwise.
struct Style {
    color: bool,
}

impl Style {
    fn detect() -> Self {
        Self {
            color: std::io::stdout().is_terminal(),
        }
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }

    fn green(&self, text: &str) -> String {
        self.paint("32", text)
    }

    fn red(&self, text: &str) -> String {
        self.paint("31", text)
    }

    fn dim(&self, text: &str) -> String {
        self.paint("2", text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answers() -> toml::Table {
        "[day01]\npart1 = 1120\nexample1 = 3\npart2 = \"abc\"\n"
            .parse()
            .unwrap()
    }

    #[test]
    fn expected_answer_reads_part_key_for_real_input() {
        assert_eq!(
            expected_answer(&answers(), 1, 1, false).as_deref(),
            Some("1120")
        );
    }

    #[test]
    fn expected_answer_reads_example_key_for_example_input() {
        assert_eq!(
            expected_answer(&answers(), 1, 1, true).as_deref(),
            Some("3")
        );
    }

    #[test]
    fn expected_answer_reads_text_answer_without_quotes() {
        assert_eq!(
            expected_answer(&answers(), 1, 2, false).as_deref(),
            Some("abc")
        );
    }

    #[test]
    fn expected_answer_is_none_for_missing_key_or_day() {
        assert_eq!(expected_answer(&answers(), 1, 2, true), None);
        assert_eq!(expected_answer(&answers(), 2, 1, false), None);
    }

    fn year_in(dir: &Path) -> Year {
        Year {
            number: 2099,
            dir: Box::leak(dir.to_string_lossy().into_owned().into_boxed_str()),
            days: &[],
        }
    }

    #[test]
    fn input_path_uses_part2_example_only_when_it_exists() {
        let dir = std::env::temp_dir().join(format!("aoc-input-path-{}", std::process::id()));
        fs::create_dir_all(dir.join("examples")).unwrap();
        let year = year_in(&dir);

        assert_eq!(input_path(&year, 3, 1, false), dir.join("inputs/day03.txt"));
        assert_eq!(
            input_path(&year, 3, 2, true),
            dir.join("examples/day03.txt")
        );

        fs::write(dir.join("examples/day03_part2.txt"), "x").unwrap();
        assert_eq!(
            input_path(&year, 3, 1, true),
            dir.join("examples/day03.txt")
        );
        assert_eq!(
            input_path(&year, 3, 2, true),
            dir.join("examples/day03_part2.txt")
        );

        fs::remove_dir_all(&dir).unwrap();
    }
}

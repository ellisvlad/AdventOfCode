pub use anyhow;
pub use colored::Colorize;

use anyhow::{bail, Context};
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub enum DatasetKind {
    Example,
    Real,
}

#[derive(Debug, Clone)]
pub struct Answers {
    pub part1: String,
    pub part2: String,
}

impl Answers {
    pub fn new(part1: impl ToString, part2: impl ToString) -> Self {
        Self {
            part1: part1.to_string(),
            part2: part2.to_string(),
        }
    }
}

impl<S1: ToString, S2: ToString> From<(S1, S2)> for Answers {
    fn from((s1, s2): (S1, S2)) -> Self {
        Self {
            part1: s1.to_string(),
            part2: s2.to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExpectedAnswers {
    pub part1: Option<String>,
    pub part2: Option<String>,
}

impl ExpectedAnswers {
    pub fn none() -> Self {
        Self { part1: None, part2: None }
    }
}

#[derive(Debug)]
pub struct AocInput {
    pub kind: DatasetKind,
    pub input: String,
    pub expected: ExpectedAnswers,
}

impl AocInput {
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.input.lines()
    }
}

pub trait AocDay {
    fn day_number() -> usize;
    fn reset(&mut self);
    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers>;
}

pub struct AocRunner {
    pub base_dir: String,
}

impl Default for AocRunner {
    fn default() -> Self {
        Self {
            base_dir: "./data".to_string(),
        }
    }
}

impl AocRunner {
    pub fn run<Day: AocDay>(&self, mut day: Day) {
        println!(
            "{} {}",
            "Running AOC day".dimmed(),
            Day::day_number().to_string().green()
        );

        // Solve example (validate):
        match self.load_example() {
            Ok(ex) => match day.solve(&ex) {
                Ok(ans) => {
                    if let Err(e) = self.check_expected(&ex, &ans) {
                        self.print_failure("FAILED EXAMPLE", &e);
                        return;
                    }
                    self.print_answers(&ex, &ans);
                    println!("{}", "Example OK".green().bold());
                }
                Err(e) => {
                    self.print_failure("FAILED EXAMPLE", &e);
                    return;
                }
            },
            Err(e) => {
                self.print_failure("FAILED TO LOAD EXAMPLE", &e);
                return;
            }
        }

        day.reset();

        // Solve user's input (print answers):
        match self.load_real() {
            Ok(real) => match day.solve(&real) {
                Ok(ans) => {
                    self.print_answers(&real, &ans);
                    println!("{}", "Done".green().bold());
                }
                Err(e) => {
                    self.print_failure("FAILED REAL INPUT", &e);
                }
            },
            Err(e) => {
                self.print_failure("FAILED TO LOAD REAL INPUT", &e);
            }
        }
    }

    fn load_example(&self) -> anyhow::Result<AocInput> {
        let input_path = Path::new(&self.base_dir).join("example.in");
        let expected_path = Path::new(&self.base_dir).join("example.expected");

        let input = std::fs::read_to_string(&input_path)
            .with_context(|| format!("Failed to read {}", input_path.display()))?;

        // example.expected format:
        // - Either "part1\npart2\n"
        // - Or a single line for part1 only
        // - Or empty file
        let expected_raw = std::fs::read_to_string(&expected_path)
            .with_context(|| format!("Failed to read {}", expected_path.display()))?;

        let mut lines = expected_raw.lines();
        let p1 = lines.next().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let p2 = lines.next().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());

        Ok(AocInput {
            kind: DatasetKind::Example,
            input,
            expected: ExpectedAnswers { part1: p1, part2: p2 },
        })
    }

    fn load_real(&self) -> anyhow::Result<AocInput> {
        let input_path = Path::new(&self.base_dir).join("userdata.in");

        let input = std::fs::read_to_string(&input_path)
            .with_context(|| format!("Failed to read {}", input_path.display()))?;

        Ok(AocInput {
            kind: DatasetKind::Real,
            input,
            expected: ExpectedAnswers::none(),
        })
    }

    fn check_expected(&self, input: &AocInput, got: &Answers) -> anyhow::Result<()> {
        if let Some(exp) = &input.expected.part1 {
            if got.part1.trim() != exp.trim() {
                bail!("Part 1 mismatch: expected {:?}, got {:?}", exp, got.part1);
            }
        }
        if let Some(exp) = &input.expected.part2 {
            if got.part2.trim() != exp.trim() {
                bail!("Part 2 mismatch: expected {:?}, got {:?}", exp, got.part2);
            }
        }
        Ok(())
    }

    fn print_answers(&self, input: &AocInput, ans: &Answers) {
        let label = match input.kind {
            DatasetKind::Example => "example",
            DatasetKind::Real => "real",
        };
        let skip_part1 = input.expected.part1.is_none().then(|| "[Not Checked]".dimmed()).unwrap_or_default();
        let skip_part2 = input.expected.part2.is_none().then(|| "[Not Checked]".dimmed()).unwrap_or_default();

        println!(
            "{} {}",
            "Dataset:".dimmed(),
            label.cyan().bold()
        );

        println!("  {} {} {}", "Part 1:".dimmed(), ans.part1.bold(), skip_part1);
        println!("  {} {} {}", "Part 2:".dimmed(), ans.part2.bold(), skip_part2);
    }

    fn print_failure(&self, header: &str, err: &anyhow::Error) {
        println!("{}", header.red().bold());
        println!("  {} {}", ">".red(), err.to_string().red());
    }
}

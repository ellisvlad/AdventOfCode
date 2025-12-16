use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Debug)]
struct Day02 {
    invalid_count: usize,
}

impl Default for Day02 {
    fn default() -> Self {
        Self {
            invalid_count: 0,
        }
    }
}

impl AocDay for Day02 {
    fn day_number() -> usize { 2 }
    fn reset(&mut self) { *self = Self::default() }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        for ranges in input.input.split(',') {
            let mut parts = ranges.split('-');
            let start = parts.next()
                .context("Missing start of range")?
                .parse::<usize>()
                .context("Failed to parse usize for start of range")?;
            let end = parts.next().context("Missing end of range")?
                .parse::<usize>()
                .context("Failed to parse usize for end of range")?;

            for n in start..=end {
                let n_str = format!("{}", n);
                if &n_str[..(n_str.len() / 2)] == &n_str[(n_str.len() / 2)..] {
                    // println!("Invalid: {}", n);
                    self.invalid_count += n;
                }
            }
        }
        Ok((self.invalid_count, "").into())
    }
}

fn main() {
    AocRunner::default()
        .run(Day02::default());
}

use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Debug)]
struct Day02 {
    invalid_part1: usize,
    invalid_part2: usize,
}

impl Default for Day02 {
    fn default() -> Self {
        Self {
            invalid_part1: 0,
            invalid_part2: 0,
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
                    // println!("Invalid part1: {}", n);
                    self.invalid_part1 += n;
                }
                if string_repeats(&n_str) {
                    self.invalid_part2 += n;
                }
            }
        }
        Ok((self.invalid_part1, self.invalid_part2).into())
    }
}

fn string_repeats(n_str: &str) -> bool {
    let bytes = n_str.as_bytes();
    let n = bytes.len();
    if n < 2 {
        return false;
    }

    for block in 1..=n / 2 {
        if n % block != 0 {
            continue;
        }
        let first = &bytes[..block];
        if bytes.chunks(block).all(|c| c == first) {
            return true;
        }
    }
    false
}

fn main() {
    AocRunner::default()
        .run(Day02::default());
}

#[test]
fn test_string_repeats_12345() {
    assert!(!string_repeats("12345"));
}

#[test]
fn test_string_repeats_123123() {
    assert!(string_repeats("123123"));
}

#[test]
fn test_string_repeats_1234123() {
    assert!(!string_repeats("1234123"));
}

#[test]
fn test_string_repeats_123123123() {
    assert!(string_repeats("123123123"));
}

use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

struct Day01 {
    dial_position: usize,
}

impl Default for Day01 {
    fn default() -> Self {
        Self {
            dial_position: 50,
        }
    }
}

impl AocDay for Day01 {
    fn day_number() -> usize { 1 }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        for input in input.lines() {
            println!("Got {}", input);
        }

        Ok(Answers::new(1, 2))
    }
}

fn main() {
    AocRunner::default()
        .run(Day01::default());
}

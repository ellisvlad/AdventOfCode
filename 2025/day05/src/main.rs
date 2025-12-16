use std::fmt::{Debug, Display};
use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Debug)]
struct Day05 {
    total_fresh: usize,
}

impl Default for Day05 {
    fn default() -> Self {
        Self {
            total_fresh: 0,
        }
    }
}

impl AocDay for Day05 {
    fn day_number() -> usize { 5 }
    fn reset(&mut self) { *self = Self::default() }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        let (ranges, ingredients) = input.input.split_once("\n\n")
            .context("Failed to parse ingredients list")?;

        let ranges = ranges.lines()
            .map(|line| -> anyhow::Result<_> {
                let (a, b) = line.split_once('-').context("Invalid ingredient range")?;
                Ok((a.parse()?, b.parse()?))
            })
            .collect::<anyhow::Result<Vec<(usize, usize)>>>()?;

        let ingredients = ingredients.lines()
            .map(|i| i.parse::<usize>().context("Ingredient not a usize"))
            .collect::<anyhow::Result<Vec<_>>>()?;

        for &ingredient in &ingredients {
            let ok = ranges.iter()
                .any(|&(start, end)| (start..=end).contains(&ingredient));
            if ok {
                self.total_fresh += 1;
            }
        }

        Ok((self.total_fresh, 0).into())
    }
}

fn main() {
    AocRunner::default()
        .run(Day05::default());
}

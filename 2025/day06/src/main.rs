use std::fmt::{Debug, Display};
use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Debug, Default)]
struct Day06 {
    result_sum: usize,
}

impl AocDay for Day06 {
    fn day_number() -> usize { 6 }
    fn reset(&mut self) { *self = Self::default() }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        let mut lines = input.lines().peekable();
        let mut values_list = Vec::new();
        while let Some(line) = lines.next() {
            if lines.peek().is_some() {
                // Numbers
                let values = parse_values_line(line)?;
                values_list.push(values);
            } else {
                // Operators
                let values_list = transpose(&values_list);
                // println!("Operators {} {:?}", line, values_list);
                for (operator, values_list) in line.split(' ').filter(|v| !v.is_empty()).zip(values_list) {
                    let result = match operator {
                        "*" => values_list.into_iter().reduce(|acc, x| acc * x),
                        "+" => values_list.into_iter().reduce(|acc, x| acc + x),
                        _ => anyhow::bail!("Unrecognised operator: {}", operator),
                    }.context("No values given for operator")?;
                    self.result_sum += result;
                }
            }
        }

        Ok((self.result_sum, 0).into())
    }
}

fn parse_values_line(line: &str) -> anyhow::Result<Vec<usize>> {
    Ok(line.split(' ')
        .filter(|v| !v.is_empty())
        .map(|v| v.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?)
}

fn transpose(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let rows = grid.len();
    let cols = grid[0].len();

    (0..cols)
        .map(|c| (0..rows).map(|r| grid[r][c]).collect())
        .collect()
}

fn main() {
    AocRunner::default()
        .run(Day06::default());
}

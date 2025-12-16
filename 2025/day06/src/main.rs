use std::fmt::{Debug, Display};
use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Debug, Default)]
struct Day06 {
    result_sum: usize,
    cephalopod_sum: usize,
}

impl AocDay for Day06 {
    fn day_number() -> usize { 6 }
    fn reset(&mut self) { *self = Self::default() }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        let lines = input.lines().collect::<Vec<_>>();

        // Part 1
        let mut peekable_lines = lines.iter().peekable();
        let mut values_list = Vec::new();
        while let Some(line) = peekable_lines.next() {
            if peekable_lines.peek().is_some() {
                // Numbers
                let values = parse_values_line(line)?;
                values_list.push(values);
            } else {
                // Operators
                let values_list = transpose(&values_list);
                // println!("Operators {} {:?}", line, values_list);
                for (operator, values_list) in line.chars().filter(|v| *v != ' ').zip(values_list) {
                    self.result_sum += do_math(operator, values_list)?;
                }
            }
        }

        // Part2
        let operators = count_spaces_after_operators(lines.last().context("Expected an operator line")?);
        let grid = lines.iter()
            .map(|v| v.chars().collect())
            .collect::<Vec<_>>();
        let transposed = transpose(&grid);
        let mut operator = '?';
        let mut values_list = Vec::new();
        for col in transposed {
            if col.iter().all(|v| *v == ' ') {
                // Empty row
                self.cephalopod_sum += do_math(operator, values_list)?;
                values_list = Vec::new();
                continue;
            }
            let last_char = *col.last().unwrap();
            if last_char != ' ' {
                operator = last_char;
            }
            let value = col.iter()
                .filter(|ch| ch.is_numeric())
                .collect::<String>()
                .parse::<usize>()?;
            values_list.push(value);
        }
        self.cephalopod_sum += do_math(operator, values_list)?;

        Ok((self.result_sum, self.cephalopod_sum).into())
    }
}

fn do_math(operator: char, values: Vec<usize>) -> anyhow::Result<usize> {
    match operator {
        '*' => values.into_iter().reduce(|acc, x| acc * x),
        '+' => values.into_iter().reduce(|acc, x| acc + x),
        _ => anyhow::bail!("Unrecognised operator: {}", operator),
    }.context("No values given for operator")
}

fn parse_values_line(line: &str) -> anyhow::Result<Vec<usize>> {
    Ok(line.split(' ')
        .filter(|v| !v.is_empty())
        .map(|v| v.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?)
}

fn transpose<V: Copy>(grid: &[Vec<V>]) -> Vec<Vec<V>> {
    let rows = grid.len();
    let cols = grid[0].len();

    (0..cols)
        .map(|c| (0..rows).map(|r| grid[r][c]).collect())
        .collect()
}

fn count_spaces_after_operators(s: &str) -> Vec<(char, usize)> {
    let mut iter = s.chars().peekable();
    let mut result = Vec::new();

    while let Some(ch) = iter.next() {
        if ch != ' ' {
            let mut spaces = 0;
            while matches!(iter.peek(), Some(' ')) {
                iter.next();
                spaces += 1;
            }
            result.push((ch, spaces));
        }
    }
    result.last_mut().map(|(_, v)| *v += 1);

    result
}

fn main() {
    AocRunner::default()
        .run(Day06::default());
}

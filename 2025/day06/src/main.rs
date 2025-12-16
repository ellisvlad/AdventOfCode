use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Default)]
struct Day06;

impl AocDay for Day06 {
    fn day_number() -> usize { 6 }
    fn reset(&mut self) {}

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        let lines: Vec<&str> = input.lines().collect();

        let part1 = solve_part1(&lines)?;
        let part2 = solve_part2(&lines)?;

        Ok((part1, part2).into())
    }
}

fn solve_part1(lines: &[&str]) -> anyhow::Result<usize> {
    let (op_line, value_lines) = lines
        .split_last()
        .context("Empty input")?;

    let values_rows: Vec<Vec<usize>> = value_lines
        .iter()
        .map(|line| parse_values_line(line))
        .collect::<anyhow::Result<_>>()?;

    let cols = transpose(&values_rows)
        .context("Cannot transpose empty values grid")?;

    op_line
        .chars()
        .filter(|&ch| ch != ' ')
        .zip(cols)
        .map(|(op, col)| do_math(op, &col))
        .sum()
}


fn solve_part2(lines: &[&str]) -> anyhow::Result<usize> {
    // Build grid of chars
    let grid: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();
    let cols = transpose(&grid)
        .context("Cannot transpose empty char grid")?;

    let mut current_op = '?';
    let mut current_vals: Vec<usize> = Vec::new();
    let mut total = 0usize;

    for col in cols {
        if col.iter().all(|&ch| ch == ' ') {
            // separator column
            total += do_math(current_op, &current_vals)?;
            current_vals.clear();
            continue;
        }

        if let Some(&last) = col.last() {
            if last != ' ' {
                current_op = last;
            }
        }

        let value = parse_digits(&col)?;
        current_vals.push(value);
    }

    total += do_math(current_op, &current_vals)?;
    Ok(total)
}

fn do_math(operator: char, values: &[usize]) -> anyhow::Result<usize> {
    let mut it = values.iter().copied();
    let first = it.next().context("No values given for operator")?;

    let out = match operator {
        '*' => it.fold(first, |acc, x| acc * x),
        '+' => it.fold(first, |acc, x| acc + x),
        _ => anyhow::bail!("Unrecognised operator: {operator}"),
    };

    Ok(out)
}

fn parse_values_line(line: &str) -> anyhow::Result<Vec<usize>> {
    line.split_whitespace()
        .map(|v| v.parse::<usize>().context("Invalid number"))
        .collect()
}

fn parse_digits(col: &[char]) -> anyhow::Result<usize> {
    let s: String = col.iter().filter(|ch| ch.is_ascii_digit()).collect();
    s.parse::<usize>().context("Invalid digits in column")
}

fn transpose<T: Clone>(grid: &[Vec<T>]) -> Option<Vec<Vec<T>>> {
    let rows = grid.len();
    let cols = grid.first()?.len();
    if cols == 0 {
        return Some(Vec::new());
    }

    Some((0..cols)
        .map(|c| (0..rows).map(|r| grid[r][c].clone()).collect())
        .collect())
}

fn main() {
    AocRunner::default()
        .run(Day06::default());
}

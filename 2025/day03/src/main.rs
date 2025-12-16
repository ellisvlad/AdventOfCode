use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Debug)]
struct Day03 {
    sum_part1: usize,
    sum_part2: usize,
}

impl Default for Day03 {
    fn default() -> Self {
        Self {
            sum_part1: 0,
            sum_part2: 0,
        }
    }
}

impl AocDay for Day03 {
    fn day_number() -> usize { 3 }
    fn reset(&mut self) { *self = Self::default() }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        for line in input.lines() {
            let max_2 = max_k_digits(line.as_bytes(), 2)?;
            let max_12 = max_k_digits(line.as_bytes(), 12)?;
            self.sum_part1 += max_2;
            self.sum_part2 += max_12;
            // println!("{} => {} {}", line, max_2, max_12);
        }
        Ok((self.sum_part1, self.sum_part2).into())
    }
}

fn max_k_digits(line: &[u8], k: usize) -> anyhow::Result<usize> {
    let mut out = Vec::with_capacity(k);
    let mut start = 0;
    for i in 0..k {
        let end = line.len() - (k - i);
        let mut best_digit = 0u8;
        let mut best_pos = start;

        for pos in start..=end {
            let d = line[pos] - b'0';
            if d > best_digit {
                best_digit = d;
                best_pos = pos;
                if best_digit == 9 {
                    break;
                }
            }
        }

        out.push(line[best_pos]);
        start = best_pos + 1;
    }
    Ok(String::from_utf8(out)?.parse()?)
}

fn main() {
    AocRunner::default()
        .run(Day03::default());
}

use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Debug)]
struct Day03 {
    joltage_sum: usize,
}

impl Default for Day03 {
    fn default() -> Self {
        Self {
            joltage_sum: 0,
        }
    }
}

impl AocDay for Day03 {
    fn day_number() -> usize { 3 }
    fn reset(&mut self) { *self = Self::default() }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        for line in input.lines() {
            let mut max_ch1 = 0;
            let mut max_ch1_i = 0;
            for (i, ch) in line[..(line.len() - 1)].chars().enumerate() {
                let ch_n = ch as u8 - '0' as u8;
                if ch_n > max_ch1 {
                    max_ch1 = ch_n;
                    max_ch1_i = i;
                }
            }
            let mut max_ch2 = 0;
            for ch in line[(max_ch1_i + 1)..].chars() {
                let ch_n = ch as u8 - '0' as u8;
                if ch_n > max_ch2 {
                    max_ch2 = ch_n;
                }
            }
            // println!("{}: {} {}", line, max_ch1, max_ch2);
            self.joltage_sum += format!("{max_ch1}{max_ch2}").parse::<usize>().unwrap();
        }
        Ok((self.joltage_sum, 0).into())
    }
}

fn main() {
    AocRunner::default()
        .run(Day03::default());
}

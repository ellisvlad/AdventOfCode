use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Default)]
struct Day07;

impl AocDay for Day07 {
    fn day_number() -> usize { 7 }
    fn reset(&mut self) {}

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        let mut lines = input.lines();
        let mut cur_line = lines.next()
            .context("Empty input")?
            .replace('S', "|");

        let mut splits = 0;
        while let Some(line) = lines.next() {
            let mut line = line.as_bytes().to_vec();
            for (i, ch) in cur_line.as_bytes().iter().enumerate() {
                if *ch == b'|' {
                    match line[i] {
                        b'.' => line[i] = b'|',
                        b'^' => {
                            splits += 1;
                            line[i - 1] = b'|';
                            line[i + 1] = b'|';
                        },
                        ch => {},
                    }
                }
            }
            cur_line = String::from_utf8_lossy(&line).to_string();
            // println!("{}", cur_line);
        }

        Ok((splits, 0).into())
    }
}

fn main() {
    AocRunner::default()
        .run(Day07::default());
}

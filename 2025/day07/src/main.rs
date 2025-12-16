use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Default)]
struct Day07;

impl AocDay for Day07 {
    fn day_number() -> usize { 7 }
    fn reset(&mut self) {}

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        let mut lines = input.lines();

        let first = lines.next().context("Empty input")?;
        let width = first.len();
        let start = first.as_bytes()
            .iter()
            .position(|&c| c == b'S')
            .context("No S in first line")?;

        let mut line = vec![Vec::<usize>::new(); width];
        line[start] = vec![1];

        let mut splits = 0usize;
        let mut next = vec![Vec::<usize>::new(); width];
        for row in lines {
            let row = row.as_bytes();
            next.iter_mut().for_each(|v| v.clear());

            for col in 0..width {
                let state = &line[col];
                if state.is_empty() {
                    continue;
                }

                match row[col] {
                    b'.' => add_shift(&mut next[col], state, 0),
                    b'^' => {
                        splits += 1;
                        if col > 0 {
                            add_shift(&mut next[col - 1], state, 1);
                        }
                        if col + 1 < width {
                            add_shift(&mut next[col + 1], state, 1);
                        }
                    }
                    _ => {}
                }
            }

            std::mem::swap(&mut line, &mut next);
        }

        let total_paths: usize = line.iter().flat_map(|v| v.iter()).sum();
        Ok((splits, total_paths).into())
    }
}

fn add_into(v: &mut Vec<usize>, idx: usize, val: usize) {
    if v.len() <= idx {
        v.resize(idx + 1, 0);
    }
    v[idx] = v[idx].saturating_add(val);
}

fn add_shift(dst: &mut Vec<usize>, src: &[usize], add: usize) {
    for (k, &ways) in src.iter().enumerate() {
        add_into(dst, k + add, ways);
    }
}

fn main() {
    AocRunner::default()
        .run(Day07::default());
}

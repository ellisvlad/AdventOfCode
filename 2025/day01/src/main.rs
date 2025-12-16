use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

#[derive(Debug)]
struct Day01 {
    dial_position: i32,
    zero_hits: usize,
    zero_passes: usize,
}

impl Default for Day01 {
    fn default() -> Self {
        Self {
            dial_position: 50,
            zero_hits: 0,
            zero_passes: 0,
        }
    }
}

impl AocDay for Day01 {
    fn day_number() -> usize { 1 }
    fn reset(&mut self) { *self = Self::default() }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        for input_line in input.lines() {
            let mut value = input_line[1..].parse::<i32>()
                .context(format!("Failed to parse line: {}", input_line))?;

            match input_line.chars().next() {
                Some('L') => value *= -1,
                Some('R') => value *= 1,
                Some(op) => anyhow::bail!(format!("Failed to parse line operation: {}: {}", op, input_line)),
                _ => anyhow::bail!(format!("Failed to parse line operation: {}", input_line)),
            }

            let prev = self.dial_position;
            let next = prev + value;

            if value > 0 {
                self.zero_passes += (next.div_euclid(100) - prev.div_euclid(100)) as usize;
            } else if value < 0 {
                // matches "next <= k*100 < prev"
                self.zero_passes += ((prev - 1).div_euclid(100) - (next - 1).div_euclid(100)) as usize;
            }

            self.dial_position = next;
            if self.dial_position % 100 == 0 {
                self.zero_hits += 1;
            }
        }

        Ok(Answers::new(self.zero_hits, self.zero_passes))
    }
}

fn main() {
    AocRunner::default()
        .run(Day01::default());
}

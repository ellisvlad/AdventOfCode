use aoc_base::{run_aoc, AocDay, anyhow};

pub struct Day1;

impl AocDay for Day1 {
    fn day_number() -> usize {
        1
    }

    fn run(&mut self) -> anyhow::Result<()> {
        if 1 == 1 {
            anyhow::bail!("Sad");
        }
        Ok(())
    }
}

fn main() {
    run_aoc(Day1);
}

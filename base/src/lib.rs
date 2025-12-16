pub use anyhow;
pub use colored::Colorize;

pub trait AocDay {
    fn day_number() -> usize;
    fn run(&mut self) -> anyhow::Result<()>;
}

pub fn run_aoc<Day: AocDay>(mut day: Day) {
    println!("Running AOC day {} ...", Day::day_number().to_string().green());
    if let Err(err) = day.run() {
        println!("{}", "FAILED".red().bold());
        println!(" > {}", err.to_string().red());
        return;
    }

    println!("{}", "Done".green().bold());
}

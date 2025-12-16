use std::fmt::{Debug, Display};

use aoc_base::{Answers, AocDay, AocInput, AocRunner, anyhow::{self, Context}};

use crate::warehouse_map::{WarehouseMap, WarehouseSpace};

mod warehouse_map;

#[derive(Debug)]
struct Day04 {
    accessible_rolls: usize,
}

impl Default for Day04 {
    fn default() -> Self {
        Self {
            accessible_rolls: 0,
        }
    }
}

impl AocDay for Day04 {
    fn day_number() -> usize { 4 }
    fn reset(&mut self) { *self = Self::default() }

    fn solve(&mut self, input: &AocInput) -> anyhow::Result<Answers> {
        let warehouse = WarehouseMap::try_from(input.input.as_str())?;
        for pos in warehouse.iter() {
            if pos.get() == WarehouseSpace::Occupied && pos.count_surrounding_occupied() < 4 {
                self.accessible_rolls += 1;
            }
        }
        Ok((self.accessible_rolls, 0).into())
    }
}

fn main() {
    AocRunner::default()
        .run(Day04::default());
}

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
        let mut warehouse = WarehouseMap::try_from(input.input.as_str())?;
        let mut next_warehouse = WarehouseMap::new(warehouse.get_width(), warehouse.get_height());
        let mut first_count = None;
        let mut last_count = 1;
        while self.accessible_rolls != last_count {
            last_count = self.accessible_rolls;
            for pos in warehouse.iter() {
                if pos.get() == WarehouseSpace::Occupied {
                    if pos.count_surrounding_occupied() < 4 {
                        self.accessible_rolls += 1;
                        next_warehouse.set(pos.x, pos.y, WarehouseSpace::Empty);
                    } else {
                        next_warehouse.set(pos.x, pos.y, WarehouseSpace::Occupied);
                    }
                }
            }
            if first_count == None {
                first_count = Some(self.accessible_rolls);
            }
            warehouse = next_warehouse.clone();
            // println!("New warehouse:\n{}", warehouse);
        }
        Ok((first_count.unwrap_or_default(), self.accessible_rolls).into())
    }
}

fn main() {
    AocRunner::default()
        .run(Day04::default());
}

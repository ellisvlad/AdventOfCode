use std::fmt::Display;

use aoc_base::anyhow::{self, Context};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WarehouseSpace {
    Empty,
    Occupied,
}

impl TryFrom<char> for WarehouseSpace {
    type Error = anyhow::Error;

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            '.' => Ok(WarehouseSpace::Empty),
            '@' => Ok(WarehouseSpace::Occupied),
            ch => anyhow::bail!("Invalid warehouse space: {:?}", ch),
        }
    }
}

#[derive(Clone)]
pub struct WarehouseMap {
    rows: Vec<Vec<WarehouseSpace>>,
}

impl TryFrom<&str> for WarehouseMap {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let line_len = value.lines().next()
            .context("Not a valid WarehouseMap")?
            .len();
        let mut rows = Vec::with_capacity(value.lines().count());
        for line in value.lines() {
            if line.len() != line_len {
                anyhow::bail!("WarehouseMap rows not equal lengths");
            }
            let row = line.chars()
                .map(WarehouseSpace::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            rows.push(row);
        }
        Ok(Self {
            rows,
        })
    }
}

impl Display for WarehouseMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, row) in self.rows.iter().enumerate() {
            for space in row {
                write!(f, "{}", match space {
                    WarehouseSpace::Empty => '.',
                    WarehouseSpace::Occupied => '@',
                })?;
            }
            if i + 1 < self.rows.len() {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct WarehouseWalker<'a> {
    warehouse: &'a WarehouseMap,
    pub x: usize,
    pub y: usize,
}

impl<'a> From<&'a WarehouseMap> for WarehouseWalker<'a> {
    fn from(warehouse: &'a WarehouseMap) -> Self {
        Self {
            warehouse,
            x: 0,
            y: 0,
        }
    }
}

impl<'a> Iterator for WarehouseWalker<'a> {
    type Item = WarehouseWalker<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.x += 1;
        let row_len = self.warehouse.rows[self.y].len();
        if self.x >= row_len {
            self.x = 0;
            self.y += 1;
        }

        if self.y >= self.warehouse.rows.len() {
            return None;
        }
        Some(*self)
    }
}

impl WarehouseWalker<'_> {
    pub fn get(&self) -> WarehouseSpace {
        self.warehouse.get(self.x, self.y)
    }

    pub fn count_surrounding_occupied(&self) -> usize {
        const OFFSETS: [(isize, isize); 8] = [
            (-1, -1), ( 0, -1), ( 1, -1),
            (-1,  0),           ( 1,  0),
            (-1,  1), ( 0,  1), ( 1,  1),
        ];

        OFFSETS
            .into_iter()
            .filter_map(|(dx, dy)| {
                let x = self.x.checked_add_signed(dx)?;
                let y = self.y.checked_add_signed(dy)?;
                Some(self.warehouse.get(x, y))
            })
            .filter(|space| matches!(space, WarehouseSpace::Occupied))
            .count()
    }
}

impl WarehouseMap {
    pub fn new(width: usize, height: usize) -> Self {
        let mut rows = Vec::with_capacity(height);
        for _ in 0..height {
            let mut row = Vec::with_capacity(width);
            for _ in 0..width {
                row.push(WarehouseSpace::Empty);
            }
            rows.push(row);
        }
        Self {
            rows,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> WarehouseSpace {
        let Some(row) = self.rows.get(y) else {
            return WarehouseSpace::Empty;
        };
        row.get(x).cloned().unwrap_or(WarehouseSpace::Empty)
    }

    pub fn get_width(&self) -> usize {
        self.rows.first()
            .map(|v| v.len())
            .unwrap_or_default()
    }

    pub fn get_height(&self) -> usize {
        self.rows.len()
    }

    pub fn iter(&self) -> WarehouseWalker<'_> {
        WarehouseWalker::from(self)
    }

    pub fn set(&mut self, x: usize, y: usize, space: WarehouseSpace) {
        let Some(row) = self.rows.get_mut(y) else {
            return;
        };
        let Some(cell) = row.get_mut(x) else {
            return;
        };
        *cell = space;
    }
}

#[test]
fn test_warehouse_map_parse() {
    let raw_data = r#"..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@."#;
    let parsed = WarehouseMap::try_from(raw_data).expect("Failed to parse");
    assert_eq!(format!("{}", parsed), raw_data);
}
/*
..xx.xx@x.
x@@.@.@.@@
@@@@@.x.@@
@.@@@@..@.
x@.@@@@.@x
.@@@@@@@.@
.@.@.@.@@@
x.@@@.@@@@
.@@@@@@@@.
x.x.@@@.x.
 */
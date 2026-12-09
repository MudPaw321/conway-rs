// █

use std::{collections::HashSet};

const OFFSETS: [(i32, i32); 8]  = [(1, -1),(-1, 1),(-1, -1),(1, 1),(-1, 0),(0, -1),(0, 1),(1, 0),];

#[derive(Eq, Hash, PartialEq, Clone)]
struct Cell(i32, i32);

struct Rules {
    min_for_alive:i8,
    max_for_alive:i8,
    min_for_birth:i8,
    max_for_birth:i8,
}

fn main() {
    let mut cells: HashSet<Cell> = HashSet::new();

    let c1: Cell = Cell(0, 0);
    let c2: Cell = Cell(1, 0);

    cells.insert(c1);
    cells.insert(c2);

    let rules: Rules = Rules { min_for_alive: 2, max_for_alive: 3, min_for_birth: 3, max_for_birth: 3 };

    for _ in 0..2 {
        for c in &cells {
            println!("({}, {}),", c.0, c.1);
        }
        cells = generation(cells, &rules);
        println!("\n");
    }
}

fn generation(mut cells: HashSet<Cell>, rules: &Rules) -> HashSet<Cell> {

    let mut to_remove: HashSet<Cell> = HashSet::new();
    let mut to_add: HashSet<Cell> = HashSet::new();

    for cell in &cells {
        if !is_cell_alive(cell, &cells, rules) {
            to_remove.insert(cell.clone());
        }

        for (dx, dy) in OFFSETS {
            let next_cell = Cell (cell.0 + dx, cell.1 + dy);
            if !cells.contains(&next_cell) && is_cell_alive(&next_cell, &cells, rules) {
                to_add.insert(next_cell);
            }
        }
    }

    cells.extend(to_add);

    cells.retain(|i| !to_remove.contains(i));

    cells
}

fn is_cell_alive(cell: &Cell, cells: &HashSet<Cell>, rules: &Rules) -> bool {
    let mut neighbours = Vec::new();
    for (dx, dy) in OFFSETS {
        let next_cell = Cell (cell.0 + dx, cell.1 + dy);
        if cells.contains(&next_cell) {
            neighbours.push(next_cell);
        }
    }
    let neigh_count = neighbours.len() as i8;
    if neigh_count < rules.min_for_alive || neigh_count > rules.max_for_alive {
        return false
    }
    true
}



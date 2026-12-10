use std::{collections::HashSet, thread::sleep, time::Duration};

const OFFSETS: [(i32, i32); 8] = [
    (1, -1),
    (-1, 1),
    (-1, -1),
    (1, 1),
    (-1, 0),
    (0, -1),
    (0, 1),
    (1, 0),
];

#[derive(Eq, Hash, PartialEq, Clone)]
struct Cell(i32, i32);

struct Rules {
    min_for_alive: i8,
    max_for_alive: i8,
    min_for_birth: i8,
    max_for_birth: i8,
}

fn main() {
    let mut cells: HashSet<Cell> = HashSet::new();

    cells.insert(Cell(6, 6));
    cells.insert(Cell(7, 7));
    cells.insert(Cell(7, 6));
    cells.insert(Cell(6, 7));
    cells.insert(Cell(8, 8));
    cells.insert(Cell(5, 5));
    cells.insert(Cell(5, 9));
    cells.insert(Cell(4, 7));
    cells.insert(Cell(4, 5));

    let rules: Rules = Rules {
        min_for_alive: 2,
        max_for_alive: 3,
        min_for_birth: 3,
        max_for_birth: 3,
    };

    for _ in 0..20 {
        for i in 0..20 {
            for j in 0..20 {
                let current_cell: Cell = Cell(i, j);
                if cells.contains(&current_cell) {
                    print!("██");
                } else {
                    print!("  ");
                }
            }
            print!("\n");
        }
        cells = generation(cells, &rules);
        sleep(Duration::new(0, 500000000));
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
            let next_cell = Cell(cell.0 + dx, cell.1 + dy);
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
        let next_cell = Cell(cell.0 + dx, cell.1 + dy);
        if cells.contains(&next_cell) {
            neighbours.push(next_cell);
        }
    }
    let neigh_count = neighbours.len() as i8;

    if cells.contains(cell) {
        if neigh_count < rules.min_for_alive || neigh_count > rules.max_for_alive {
            return false;
        }
    } else {
        if neigh_count < rules.min_for_birth || neigh_count > rules.max_for_birth {
            return false;
        }
    }
    return true;
}

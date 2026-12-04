// Game of Life, Week 12: grid, display, neighbor counts, the rule for one cell.

const ROWS: usize = 10;
const COLS: usize = 20;
type Grid = [[bool; COLS]; ROWS];

// Creates a new grid.
// Returns: a ROWS x COLS grid where every cell is dead (false).
pub fn new_grid() -> Grid {
    [[false; COLS]; ROWS]
}

// Prints the grid, one line per row: '#' for a live cell, '.' for a dead cell.
// Parameter: grid, borrowed because the function only reads it.
pub fn print_grid(grid: &Grid) {
    for row in grid {
        for cell in row {
            if *cell {
                print!("#");
            } else {
                print!(".");
            }
        }
        // new line after each row, not after each cell
        println!();
    }
}

// Counts the live neighbors of the cell at (row, col).
// Parameters: grid to read; row and col of the cell (must be inside the grid).
// Returns: a number from 0 to 8. The cell is not its own neighbor,
// and positions beyond the edge count as dead (the grid does not wrap).
pub fn count_neighbors(grid: &Grid, row: usize, col: usize) -> u8 {
    let mut count = 0;
    for dr in -1..=1 {
        for dc in -1..=1 {
            if dr == 0 && dc == 0 {
                continue;
            }
            // usize cannot be negative, so row - 1 at row 0 would crash.
            // Do the math in i32, check the edges, then convert back to usize.
            let r = row as i32 + dr;
            let c = col as i32 + dc;
            let inside = r >= 0 && r < ROWS as i32 && c >= 0 && c < COLS as i32;
            if inside && grid[r as usize][c as usize] {
                count += 1;
            }
        }
    }
    count
}

// The rule for one cell: does it live in the next generation?
// Parameters: alive = is the cell alive now; neighbors = its live neighbors (0 to 8).
// Returns: true if the cell is alive in the next generation.
// Only 3 cases give true (see design/truth_table.md): birth with 3, survival with 2 or 3
pub fn next_state(alive: bool, neighbors: u8) -> bool {
    match (alive, neighbors) {
        (false, 3) | (true, 2) | (true, 3) => true,
        _ => false,
    }
}

// Debug view: each cell's neighbor count as a digit, one line per row,
// in the same 10 x 20 shape as print_grid.
// Parameter: grid, borrowed because the function only reads it.
pub fn print_neighbor_counts(grid: &Grid) {
    for row in 0..ROWS {
        for col in 0..COLS {
            let n = count_neighbors(grid, row, col);
            print!("{}", n);
        }
        println!();
    }
}

// Menu option 6: shows this week's work on a hardcoded starting grid.
// Prints the grid, its neighbor counts, and what next_state says for one cell.
// It does not run generations yet.
pub fn play() {
    let mut grid = new_grid();
    // vertical line of 3 live cells in the middle
    grid[4][10] = true;
    grid[5][10] = true;
    grid[6][10] = true;

    println!("Starting grid:");
    print_grid(&grid);

    println!();
    println!("Neighbor counts:");
    print_neighbor_counts(&grid);
    // preview the rule on one cell (no generation is run)
    let alive = grid[5][9];
    let neighbors = count_neighbors(&grid, 5, 9);
    let next = next_state(alive, neighbors);
    println!();
    println!(
        "Cell (5, 9) has {} neighbors. Alive next generation: {}",
        neighbors, next
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // Supplied by the instructor.
    #[test]
    fn live_1_dies() {
        assert!(!next_state(true, 1));
    }

    #[test]
    fn live_2_survives() {
        assert!(next_state(true, 2));
    }

    #[test]
    fn dead_3_born() {
        assert!(next_state(false, 3));
    }

    // Cases from design/truth_table.md, written before next_state.
    #[test]
    fn dead_2_stays_dead() {
        assert!(!next_state(false, 2));
    }

    #[test]
    fn dead_8_stays_dead() {
        assert!(!next_state(false, 8));
    }

    #[test]
    fn live_0_dies() {
        assert!(!next_state(true, 0));
    }

    #[test]
    fn live_4_dies() {
        assert!(!next_state(true, 4));
    }
    #[test]
    // count_neighbors at the corner and in the middle (see design/hand_counts.md).
    fn corner_counts_without_panic() {
        let mut grid = new_grid();
        grid[0][0] = true;
        grid[1][0] = true;
        grid[2][0] = true;
        assert_eq!(count_neighbors(&grid, 0, 0), 1);
        assert_eq!(count_neighbors(&grid, 1, 1), 3);
    }

    #[test]
    fn middle_of_line_has_two_neighbors() {
        let mut grid = new_grid();
        grid[4][10] = true;
        grid[5][10] = true;
        grid[6][10] = true;
        assert_eq!(count_neighbors(&grid, 5, 10), 2);
    }
}

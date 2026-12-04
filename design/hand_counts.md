# Verifying count_neighbors by hand

Rows and columns count from 0, like the array.
For each cell, I counted the live cells touching it (8 directions),
without counting the cell itself. Cells beyond the edge count as dead.

## 1. Middle: vertical line at (4,10), (5,10), (6,10)

Grid (rows 3-7, columns 9-11):

|       | col 9 | col 10 | col 11 |
|-------|-------|--------|--------|
| row 3 | .     | .      | .      |
| row 4 | .     | #      | .      |
| row 5 | .     | #      | .      |
| row 6 | .     | #      | .      |
| row 7 | .     | .      | .      |

My counts by hand:

|       | col 9 | col 10 | col 11 |
|-------|-------|--------|--------|
| row 3 | 1     | 1      | 1      |
| row 4 | 2     | 1      | 2      |
| row 5 | 3     | 2      | 3      |
| row 6 | 2     | 1      | 2      |
| row 7 | 1     | 1      | 1      |

Examples: (5,10) has # above and # below = 2. (5,9) touches all three # = 3.

Program output (print_neighbor_counts, rows 3-7):

    00000000011100000000
    00000000021200000000
    00000000032300000000
    00000000021200000000
    00000000011100000000

Result: the program agrees with my hand counts.

## 2. Corner: vertical line at (0,0), (1,0), (2,0)

Grid (rows 0-3, columns 0-1):

|       | col 0 | col 1 |
|-------|-------|-------|
| row 0 | #     | .     |
| row 1 | #     | .     |
| row 2 | #     | .     |
| row 3 | .     | .     |

My counts by hand:

|       | col 0 | col 1 |
|-------|-------|-------|
| row 0 | 1     | 2     |
| row 1 | 2     | 3     |
| row 2 | 1     | 2     |
| row 3 | 1     | 1     |

Examples: (0,0) is a corner, so only 3 neighbors are inside the grid;
only (1,0) is alive = 1. (1,1) touches all three # = 3.

Program output (print_neighbor_counts, rows 0-3, after temporarily
setting the 3 cells in play):

    12000000000000000000
    23000000000000000000
    12000000000000000000
    11000000000000000000

Result: the program agrees with my hand counts, and it does not panic
at the corner or the left edge.

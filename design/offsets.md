# The eight neighbor offsets

Each square shows (dr, dc): dr is the change in row, dc is the change in column,
starting from the middle cell. Rows grow downward and columns grow to the right.

|              | dc = -1  | dc = 0     | dc = +1  |
|--------------|----------|------------|----------|
| **dr = -1**  | (-1, -1) | (-1, 0)    | (-1, +1) |
| **dr = 0**   | (0, -1)  | X (0, 0)   | (0, +1)  |
| **dr = +1**  | (+1, -1) | (+1, 0)    | (+1, +1) |

The middle square (0, 0) is crossed out with X because it is the cell itself,
and a cell is not its own neighbor. That leaves exactly 8 neighbors.

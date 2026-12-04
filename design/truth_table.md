# Truth table for next_state

| alive | neighbors | next  |
|-------|-----------|-------|
| false | 0         | false |
| false | 1         | false |
| false | 2         | false |
| false | 3         | true  |
| false | 4         | false |
| false | 5         | false |
| false | 6         | false |
| false | 7         | false |
| false | 8         | false |
| true  | 0         | false |
| true  | 1         | false |
| true  | 2         | true  |
| true  | 3         | true  |
| true  | 4         | false |
| true  | 5         | false |
| true  | 6         | false |
| true  | 7         | false |
| true  | 8         | false |

Only 3 of the 18 rows give a live cell: a dead cell with 3 neighbors is born,
and a live cell with 2 or 3 neighbors survives.

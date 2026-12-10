# Day 3 - Foggy Forest

[All solutions](../README.md) | [Official puzzle](https://adventofcode.com/2026/day/3)

## Part 1

### Task

The map uses `#` for trees and `.` for empty ground. Count the grid-aligned squares with a tree at each of their four corners.

### Approach

Treat each tree as a potential top-left corner. Try every positive side length that fits to its right and below it, and check whether the other three corners are trees. Each square has one top-left corner, so it is counted once.

The tree-pair variant collects the coordinates of all trees. It tries each pair as the top-left and bottom-right corners. If the horizontal and vertical gaps match, it checks the two remaining corners directly in the map.

### Complexity

- **Time** `O(n³)` in the worst case when trying side lengths on an `n × n` map. The tree-pair variant takes `O(n² + t²)` to scan the map and check pairs among its `t` trees.
- **Space** `O(1)` extra space when trying side lengths and `O(t)` when storing tree coordinates.

## Part 2

### Task

Count squares at any orientation, including the grid-aligned squares from Part 1. All four corners must still be trees.

### Approach

Visit the map row by row. Pair each tree with trees farther right in its row or in lower rows, treating each pair as the endpoints of a diagonal. Rotate that diagonal by 90° around its midpoint to find the other two corners. Use doubled coordinates to check whether the corners land on grid points, then check whether both contain trees. Divide the total by two because each square has two diagonals.

The tree-pair variant collects tree coordinates in one pass and checks each pair with the same diagonal calculation.

### Complexity

- **Time** `O(n⁴)` in the worst case when scanning the remaining cells for each tree. The tree-pair variant takes `O(n² + t²)` to collect the trees and check each pair.
- **Space** `O(1)` extra space when scanning the grid and `O(t)` when storing tree coordinates.

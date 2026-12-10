# Day 3 - Foggy Forest

[All solutions](../README.md) | [Official puzzle](https://adventofcode.com/2026/day/3)

## Part 1

### Task

The map uses `#` for trees and `.` for empty ground. Count the grid-aligned squares with a tree at each of their four corners.

### Approach

Treat each tree as a potential top-left corner. Try every positive side length that fits to its right and below it, and check whether the other three corners are trees. Each square has one top-left corner, so it is counted once.

### Complexity

- **Time** `O(n³)` in the worst case for an `n × n` map. Each cell can require checking up to `n - 1` side lengths.
- **Space** `O(1)` extra space for coordinates and counters.

## Part 2

### Task

Count squares at any orientation, including the grid-aligned squares from Part 1. All four corners must still be trees.

### Approach

Visit the map row by row. Pair each tree with trees farther right in its row or in lower rows, treating each pair as the endpoints of a diagonal. Rotate that diagonal by 90° around its midpoint to find the other two corners. Use doubled coordinates to check whether the corners land on grid points, then check whether both contain trees. Divide the total by two because each square has two diagonals.

### Complexity

- **Time** `O(n⁴)` in the worst case. Each tree can scan up to `n²` later cells for a second endpoint.
- **Space** `O(1)` extra space for coordinates and counters.

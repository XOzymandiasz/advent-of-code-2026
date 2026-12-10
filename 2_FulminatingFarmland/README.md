# Day 2 - Fulminating Farmland

[All solutions](../README.md) | [Official puzzle](https://adventofcode.com/2026/day/2)

## Part 1

### Task

A robot starts on red in the repeating waypoint sequence `roygbv`. Each program letter sends it forward to the next waypoint of that color. Find the total distance traveled.

### Approach

Number the colors from 0 to 5 in cycle order. Starting at red, compute each forward distance as `(target - current - 1).rem_euclid(6) + 1`. This gives six steps when the two colors match. Add the distance and use the target as the starting color for the next instruction.

### Complexity

- **Time** `O(n)` for `n` instructions, with constant work per move.
- **Space** `O(1)` extra space for the current color and total distance.

## Part 2

### Task

Rearrange the program to make the robot travel as far as possible. Return the maximum total distance.

### Approach

Sort the instructions in the order `r, v, b, g, y, o`, then use the same distance calculation. Each forward move costs six steps minus the backward gap between the colors. Visiting the required colors in backward order from red minimizes the sum of those gaps. Consecutive instructions of the same color each give a full six-step lap.

### Complexity

- **Time** `O(n log n)` in the worst case for sorting, followed by one linear scan.
- **Space** `O(n)` extra space for the vector of instructions and the reordered string.

# Day 1 - Dusty Shed

[All solutions](../README.md) | [Official puzzle](https://adventofcode.com/2026/day/1)

## Part 1

### Task

The input lists one container ID per line. Find the three distinct IDs that appear most often and return their product.

### Approach

Scan the input once, counting each ID in a `HashMap` and keeping the three most frequent IDs in descending order of count. After incrementing a count, update the ID's existing ranking entry or insert it in third place if its count exceeds the count there. Move the updated entry up while its count exceeds the preceding entry's count. After the scan, multiply the three ranked IDs.

### Complexity

- **Time** `O(n)` on average for `n` input IDs. Each ID updates one count and at most three ranking slots.
- **Space** `O(k)` for the counts of `k` distinct IDs. The ranking uses three slots.

### Sorting variant

The sorting-based variant counts all IDs first, sorts the distinct entries by count in descending order, and multiplies the first three IDs. It takes expected `O(n + k log k)` time and `O(k)` extra space.

## Part 2

### Task

Using the same input, find the three distinct IDs that appear least often and return their product.

### Approach

Count each ID in a `HashMap`, then sort the `(id, count)` pairs by count in ascending order. Take the first three pairs and multiply their IDs.

### Complexity

- **Time** `O(n + k log k)` on average for `n` input IDs and `k` distinct IDs. Counting takes expected linear time, and sorting uses the `k` distinct entries.
- **Space** `O(k)` for the frequency map and the vector of pairs.

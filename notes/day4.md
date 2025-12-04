# Day 4: Printing Department

## Part 1

The puzzle presents a grid where `@` represents rolls of paper and `.` represents empty space. We need to find which rolls of paper can be accessed by a forklift.

A roll is accessible if it has **fewer than 4 adjacent rolls** in the 8 neighboring positions (up, down, left, right, and 4 diagonals).

### Approach
1. Parse the input into a 2D grid of characters
2. For each cell containing `@`, count how many of its 8 neighbors also contain `@`
3. If the count is less than 4, the roll is accessible
4. Sum up all accessible rolls

### Solution
Simple grid traversal with neighbor counting. Time complexity: O(n*m) where n and m are the grid dimensions.

## Part 2

Now we need to repeatedly remove accessible rolls until no more can be removed, counting the total.

### Approach
1. Start with the initial grid
2. In each iteration, find all rolls with fewer than 4 adjacent rolls
3. Remove all those rolls simultaneously (set them to `.`)
4. Repeat until no more rolls can be removed
5. Return the total count of removed rolls

### Solution
Iterative simulation. Each round we collect all currently accessible rolls and remove them in batch. This is important because removing rolls changes what's accessible - we need to evaluate all positions before removing any in a given round.

Time complexity: O(k * n * m) where k is the number of iterations needed and n*m is the grid size.

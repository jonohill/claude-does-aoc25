# Day 12: Christmas Tree Farm

## Problem Summary
A 2D bin packing puzzle with polyomino shapes. Given a set of standard present shapes (polyominos) and regions with specified dimensions and piece requirements, determine how many regions can fit all their required presents.

## Part 1
The key insight is that this is a constraint satisfaction problem that can be solved with backtracking:

1. **Parse shapes**: Each shape is defined as a grid of '#' and '.' characters
2. **Generate orientations**: For each shape, pre-compute all 8 possible orientations (4 rotations × 2 flips), storing only unique ones
3. **Backtracking solver**: For each region, try to place all required pieces using depth-first search with backtracking
4. **Pruning**: Before attempting placement, check if total cells needed exceeds available grid space

The solver places pieces one by one, trying all positions and orientations. If a piece cannot be placed anywhere, backtrack and try a different configuration.

## Key Optimizations
- Pre-compute all shape orientations during parsing
- Quick pruning based on total area needed vs available
- Use HashSet to deduplicate equivalent orientations

## Answer
Part 1: **414**

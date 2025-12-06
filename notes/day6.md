# Day 6: Trash Compactor

## Problem Summary

We're helping a young cephalopod with her math homework. The worksheet contains math problems arranged vertically in columns:
- Each problem has numbers stacked vertically
- The operator (`+` or `*`) is at the bottom
- Problems are separated by full columns of spaces

Example:
```
123 328  51 64
 45  64 387 23
  6  98 215 314
*   +   *   +  
```

This represents 4 problems: `123*45*6`, `328+64+98`, `51*387*215`, `64+23+314`.

## Part 1

Parse the worksheet and compute the grand total of all problem answers.

### Approach
1. Find the maximum line length and pad all lines to equal length
2. Identify "separator columns" where every character is a space
3. Group consecutive non-separator columns into problems
4. For each problem, extract numbers and the operator from its columns
5. Compute each problem's result (sum for `+`, product for `*`)
6. Sum all results

### Solution
The key insight is that problems are separated by columns where ALL rows contain spaces. Once you identify these separator columns, you can extract each problem's data from its column range.

**Part 1 Answer:** 5595593539811

## Part 2

Cephalopod math is read differently! Numbers are written vertically column-by-column (most significant digit at top, least significant at bottom), and problems are read right-to-left.

Example column `6, 2, 3` (top to bottom) = 623

### Approach
1. Reuse the same column boundary detection from Part 1
2. Process problems from right to left
3. Within each problem, process columns from right to left
4. For each column, read digits from top to bottom to form the number
5. Extract the operator (still at the bottom row)

**Part 2 Answer:** 10153315705125

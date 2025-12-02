# Day 2: Gift Shop

## Problem Summary

Find "invalid" product IDs within given ranges. Invalid IDs are numbers made of a repeating digit pattern.

- **Part 1**: Pattern repeated exactly twice (e.g., `55`, `6464`, `123123`)
- **Part 2**: Pattern repeated at least twice (e.g., `55`, `555`, `5555`, `123123`, `123123123`)

## Approach

The naive approach would be to check every number in each range, but ranges can contain billions of numbers (e.g., `1188511880-1188511890`). Instead, I generate candidate invalid IDs directly:

1. For each possible pattern length (1, 2, 3, ... up to half the max digits)
2. For each pattern value (e.g., for length 2: 10-99)
3. Repeat the pattern the required number of times
4. Check if the resulting number falls within any range

This makes the algorithm O(number of invalid candidates) rather than O(sum of range sizes).

For Part 2, I use a `HashSet` to avoid counting duplicates (e.g., `1111` could be generated as "11" repeated twice OR "1" repeated four times).

## Key Insight

Generating candidates is much faster than checking every number. The number of valid "repeated pattern" numbers up to N digits is relatively small compared to the size of the ranges.

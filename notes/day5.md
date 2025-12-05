# Day 5: Cafeteria

## Problem Summary

The puzzle involves checking ingredient freshness based on ID ranges.

**Part 1:** Given a list of ranges and a list of ingredient IDs, count how many IDs fall within any range.

**Part 2:** Count the total number of unique IDs covered by all ranges (ignoring the ingredient list).

## Solution Approach

### Part 1
Simple range containment check - for each ingredient ID, check if it falls within any of the given ranges.

### Part 2
The key insight is handling overlapping ranges. The solution:
1. Sort ranges by their start position
2. Merge overlapping/adjacent ranges into a single range
3. Sum up the size of each merged range (`end - start + 1`)

For example, ranges `10-14` and `12-18` merge into `10-18` (9 IDs), avoiding double-counting the overlap.

## Complexity
- Part 1: O(n × m) where n = number of IDs, m = number of ranges
- Part 2: O(m log m) for sorting, O(m) for merging

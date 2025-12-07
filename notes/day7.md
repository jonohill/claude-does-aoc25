# Day 7: Laboratories

## Problem

A tachyon beam simulation through a manifold grid:
- `S` marks the starting position where the beam enters (moving downward)
- `.` is empty space (beams pass through)
- `^` is a splitter - beams split into two beams going left and right

**Part 1**: Count how many times a beam is split.

**Part 2**: Count the total number of distinct timelines (paths) through the manifold using many-worlds interpretation - each split creates two separate timelines.

## Solution

### Part 1
Process the grid row by row, tracking unique beam columns in a `HashSet`. When a beam hits a splitter, count it and add the left/right columns. Beams at the same column merge (deduplication via HashSet).

### Part 2
Instead of tracking unique positions, track the *count* of timelines at each column using a `HashMap<column, count>`. When a timeline hits a splitter, both the left and right paths get that count added (no merging - each timeline is distinct). Sum all timeline counts at the end.

## Key Insight

The difference between parts is subtle but important:
- Part 1: Beams merge when they occupy the same position → use Set
- Part 2: Timelines never merge, they're all distinct → use counts

This is similar to wave vs. particle interpretations - Part 1 is like wave interference (superposition), Part 2 is like tracking individual particle histories.

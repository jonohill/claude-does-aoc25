# Day 9: Movie Theater

## Problem Summary
Given a list of red tile coordinates that form a closed loop connected by straight lines (horizontal or vertical), find the largest rectangle using red tiles as opposite corners.

## Part 1
Simple brute force: check all pairs of red tiles and compute the rectangle area. The area is `(|x2 - x1| + 1) * (|y2 - y1| + 1)` since we count tiles, not gaps.

## Part 2
The rectangle can only include red or green tiles:
- Green tiles connect consecutive red tiles in the list (forming a closed polygon)
- All tiles inside the polygon are also green

The challenge is efficiently checking if a rectangle is entirely within the colored region.

### Key Insights
1. The polygon is rectilinear (only horizontal/vertical edges)
2. Use ray casting to determine if a point is inside: count horizontal edge crossings going upward
3. To check if a horizontal segment is inside, verify both endpoints are inside AND no vertical edge of the polygon crosses the segment into exterior space
4. **Critical optimization**: Don't check every row in a rectangle. Only check:
   - Rows at critical y-coordinates (where red tiles exist)
   - One representative row between each pair of consecutive critical y-values
   
   This reduces the check from potentially millions of rows to just ~500 checks.

### Complexity
- Part 1: O(n²) where n = number of red tiles
- Part 2: O(n² * n * m) where m = number of polygon edges, but with coordinate compression making n checks per rectangle instead of the full height

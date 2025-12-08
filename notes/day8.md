# Day 8: Playground

## Problem Summary

Junction boxes are positioned in 3D space. We need to connect them with strings of lights by choosing the closest pairs of boxes, building circuits as we go.

## Part 1

Connect the 1000 closest pairs of junction boxes (by Euclidean distance), then multiply the sizes of the three largest circuits.

**Approach:**
1. Generate all possible pairs and compute their squared distances (avoiding sqrt for efficiency)
2. Sort pairs by distance
3. Use **Union-Find** (Disjoint Set Union) to track which boxes are in the same circuit
4. Process the first 1000 pairs, connecting them
5. Find the three largest circuit sizes and multiply them

## Part 2

Continue connecting until all boxes form a single circuit. Return the product of the X coordinates of the last two boxes connected.

**Approach:**
- Same Union-Find approach, but now we track how many separate circuits remain
- When a union actually connects two different circuits, decrement the count
- Stop when there's only 1 circuit remaining, and return the X product

## Key Data Structure: Union-Find

Union-Find with path compression and union by rank provides near O(1) operations for:
- `find(x)`: Find the root/representative of x's set
- `union(x, y)`: Merge two sets, returns whether they were already connected

This is a classic algorithm for minimum spanning tree problems (Kruskal's algorithm), which this problem essentially is - we're building an MST by processing edges in order of weight.

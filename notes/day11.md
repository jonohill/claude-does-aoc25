# Day 11: Reactor

## Problem Summary

Given a directed graph of devices where each device connects to other devices, count paths between specific nodes.

- **Part 1**: Count all paths from `you` to `out`
- **Part 2**: Count paths from `svr` to `out` that pass through **both** `dac` and `fft`

## Solution Approach

### Part 1
Simple memoized DFS path counting. Since the graph is a DAG (data only flows forward), we can memoize the number of paths from each node to `out` and avoid recomputation.

### Part 2
Extended the memoization to track additional state: whether we've visited `dac` and `fft` so far on the current path. The memo key becomes `(node, visited_dac, visited_fft)`, giving us at most 4x the states to track.

When we reach `out`, we only count it as a valid path if both `dac` and `fft` have been visited.

## Complexity
- Time: O(V + E) with memoization, where V is vertices and E is edges
- Space: O(V) for part 1, O(4V) = O(V) for part 2

Very fast solution - both parts run in under 1ms.

# Day 3: Lobby

## Problem Summary

You have banks of batteries, each labeled with a joltage rating (1-9). For each bank (line of input), you must select exactly two batteries and the resulting joltage is the two-digit number formed by those digits in order.

## Part 1

Find the maximum possible joltage from each bank and sum them all.

### Approach

For each bank, try all pairs of positions (i, j) where i < j, form the two-digit number `digits[i] * 10 + digits[j]`, and track the maximum. This is O(n²) per line but the lines are short so it's fine.

A more clever approach would be to find the maximum digit in the string, then find the maximum digit that appears after it - but the brute force is simple and fast enough.

## Part 2

Now select exactly 12 batteries to form the largest 12-digit number.

### Approach

This is a classic greedy selection problem. For each position in our 12-digit result:
1. Determine the valid range of indices we can pick from - we need to leave enough digits remaining to complete our selection
2. Pick the largest digit in that valid range
3. Continue from after that position

The key insight is that if we have `n` digits left to pick and `len - current_position` digits remaining in the string, we can pick any digit up to index `len - n` (leaving exactly `n-1` digits for the remaining positions).

This runs in O(n × k) time where n is the line length and k is the number of digits to select (12).

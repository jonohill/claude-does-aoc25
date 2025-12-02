# Day 1: Secret Entrance

## Problem Summary

A safe dial puzzle where you follow rotation instructions (L/R with a distance) on a circular dial numbered 0-99, starting at position 50.

## Part 1

Count how many times the dial **ends** at position 0 after a rotation.

**Solution**: Simple modular arithmetic. Track position and apply `rem_euclid(100)` after each move.

## Part 2

Count how many times the dial **passes through or lands on** position 0 during any rotation.

**Key insight**: You need to count every time you cross 0, not just when you end there. The tricky part is handling the case where you *start* at 0 - moving away from 0 doesn't count as hitting it.

**Solution**: For each direction, calculate how many steps until you first reach 0:
- Going **left** from position P: takes P steps (or 100 if already at 0)
- Going **right** from position P: takes (100 - P) steps (or 100 if already at 0)

If the distance is >= steps to first zero, count `1 + (remaining_distance / 100)` zeros.

## Complexity

- Time: O(n) where n = number of rotations
- Space: O(1)

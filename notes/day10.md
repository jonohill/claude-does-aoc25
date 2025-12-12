# Day 10: Factory

## Part 1
Configure indicator lights by pressing buttons. Each button toggles specific lights (XOR operation). Find the minimum number of button presses to match the target pattern.

**Key insight**: Since pressing a button twice cancels out, each button is either pressed 0 or 1 times. This reduces to finding the minimum-weight subset of buttons whose XOR equals the target.

**Approach**: 
- For small numbers of buttons (≤20), enumerate all 2^n subsets
- For larger cases, use meet-in-the-middle to split buttons into two halves

## Part 2
Now buttons increment counters instead of toggling lights. Find minimum presses to reach target joltage values.

**Key insight**: This is an Integer Linear Programming problem:
- Variables: x_i = number of times to press button i
- Constraints: For each counter j, sum of x_i for all buttons affecting j = target[j]
- Objective: Minimize sum(x_i) subject to x_i ≥ 0

**Approach**:
1. Use Gaussian elimination to reduce the system to row echelon form
2. Identify "free" variables (non-pivot columns)
3. Search over possible values of free variables
4. For each assignment, back-substitute to find basic (pivot) variables
5. Track the minimum sum where all variables are non-negative integers

The Gaussian elimination dramatically reduces the search space by expressing basic variables in terms of free variables, making an otherwise intractable search feasible.

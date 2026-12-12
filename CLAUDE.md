# Advent of Code 2026

Rust solutions, one crate per puzzle, in a single Cargo workspace (`members = ["dec*/puzzle*"]`).

## Layout

- `aoc26/`: library plus the single `aoc26` binary. Run `aoc26 -d <day> -p <puzzle> [-i input.txt]` (`-i` defaults to `input.txt`).
  - `src/days/dayNN.rs`: one module per day with `part1` and `part2` (take the input text, return the answer text) and that day's tests. `src/days/mod.rs` dispatches by day and puzzle.
  - `src/util/`: shared helpers (`grid` parsing/BFS/neighbours, `fraction`, `colors`, `parse`, `hash`). Reuse these before writing new ones.
  - `src/cli.rs` parses arguments, `src/lib.rs` has `run(day, puzzle, input)`.
  - To add a day: write `dayNN.rs`, add `pub mod dayNN;` and a line in `solver()` in `days/mod.rs`.
- `decNN/puzzle1`, `decNN/puzzle2`: the original standalone crates, kept for reference (`aoc26` reproduces their output on every real input). Each has `Cargo.toml` (package `decNN-puzzleN`, edition 2024, no dependencies) and `src/main.rs`; they take an optional input path and default to `input.txt`, so run them from the puzzle folder.
- `input.txt` is gitignored (AoC asks people not to publish inputs). Michael usually drops it in `decNN/`; copy it into the puzzle folder.

## Status (as of 2026-12-12)

- dec01 to dec12: solved

## How we work

- Michael describes the puzzle, often with a worked example, and works through what approach to take first. Answer that, recommend one, and implement after the go-ahead.
- Michael commits and pushes. Don't commit unless asked.
- Put unit tests in `main.rs`, including the puzzle's worked example. Check a clever method against brute force or an independent solve.
- Report the answer first.

## Techniques used (dec01 to dec12)

- dec01: frequency count in a `HashMap`, sort by (count, value) with an explicit tie-break so results are deterministic, take the product of the top 3 (puzzle 1) or bottom 3 (puzzle 2).
- dec02: a program of colours walks an infinite repeating track `roygbv`, each move strictly forward, so the cost is the forward gap mod 6 with 0 meaning a full lap of 6. Puzzle 1 simulates. Puzzle 2 reorders the program to maximise distance: the per-move gaps telescope to the final colour, so total = last colour + 6 * (moves that are not ascents). Put every red first, then the rest in descending order. Checked against brute force over every multiset up to 7 items.
- dec03: count squares whose four corners are `#`. Puzzle 1 (axis-aligned) fixes the top edge pair and reads the side length off the column gap. Puzzle 2 (any rotation) takes every pair of points as one side vector (dr, dc), rotates it 90 degrees to find the other two corners, and counts each square once by only accepting the side with dr >= 0 and dc > 0. Signed coordinates because corners can fall off the grid. Full n x n grids hold n^2 (n^2 - 1) / 12 squares, used as a test.
- dec04: shortest repeating pattern that, repeated and truncated, produces a line with `?` wildcards. A period p is valid if every residue class mod p holds at most one distinct colour. Puzzle 1 does this per line and sums; puzzle 2 joins all lines into one string and records the required colour per pattern slot, bailing at the first clash. Checked against a slow pairwise reference on every short string.
- dec05: calculator with buttons (append digits, multiply, integer divide, replace digits, octal-as-decimal, backspace). Puzzle 1 explores every value reachable in at most 3 presses, de-duplicating per step. Puzzle 2 has no press limit but a 4-digit display, so it is a reachability search (DFS with a seen set) over displayed values; a press whose result does not fit has no effect. A button's effect depends only on the number shown, so each value is expanded once and cycles terminate. `checked_*` arithmetic so overflow is rejected, not wrapped.
- dec06: graph of lights as an adjacency list. Corners have degree 2; BFS distances from corners give coordinates. Puzzle 1 finds the node equidistant from all four corners. Puzzle 2 rebuilds a full grid, then tries the 8 symmetries of the square (swap, flip x, flip y) plus a translation to place the known lights and read off the target.
- dec07: nodes can have several position rules, each an alternative way to locate them. Puzzle 1 resolves on demand. Puzzle 2 needed Gaussian elimination over exact fractions (own `Fraction` type, so midpoints never lose precision), because forward and reverse propagation could not determine the target. Each rule is one linear equation; x and y share coefficients.
- dec08: a string grows by appending reversed copies of earlier positions, so every character is a copy of an earlier one. Never build the string. Follow each position's copies back until reaching the seed. Puzzle 2 is the same trace at a much larger offset, which is the scale trap. A straightforward generator is kept to check the trace-back.
- dec09: PCB trace repair. Model shared edges between cells as Unknown/Yes/No; every non-`#` cell has exactly 2 open sides. Puzzle 1 is propagation to a fixpoint. Puzzle 2 reuses it inside DFS (clone the board, branch on an unknown edge next to a cell with one open side) and prunes any closed loop shorter than the count of non-`#` cells. Needs a big-stack thread for deep recursion.
- dec10: robots in mazes. Puzzle 1 is one BFS per robot (grids are separate walled-off regions, one shelter each). Puzzle 2 broadcasts one instruction string to all robots at once, so the state is the tuple of robot positions and plain BFS overruns. A* over joint states with heuristic = max single-robot distance to its shelter (admissible); per-robot move tables with local cell ids, fixed-size array state, Fx-style hasher, bucket queue by f.
- dec11: tiny accumulator machine (`acc = acc + X`, `acc = X - acc`, optional `if acc < Y` / `> Y`, strict). Puzzle 1 is a plain interpreter. Puzzle 2 counts the starting values that end on a target, which roughly doubles at each step if you enumerate. Instead push a piecewise-constant count function c(y) forward through each instruction: skipped parts stay put, fired parts shift or mirror, overlaps are summed by a sweep. The piece count grows only linearly in the number of instructions. Counts in `u128` with overflow checks. Checked against brute force on random programs and against the explicit set method on prefixes.
- dec12: recursive room tiling (each room has an n x n layout of room letters plus a final form; substitute k times, then find the shortest path from any open left-column cell to any open right-column cell). Never build the grid. For each (room, level) keep a boundary-to-boundary distance table over open edge cells. Compose a level from its n x n children: unit-cost seam edges between matching portals plus the children's tables, then Dijkstra from each boundary cell. Prune boundary cells that reach no other boundary cell, which keeps the tables small. Distances in `u64`. Checked against brute-force BFS on literally expanded grids at small levels. Run as `main [input] [start room] [recursions]`; the real-input test skips itself when `input.txt` is missing. Puzzle 2 was a closing message, not a puzzle.
Pattern: puzzle 2 tends to break puzzle 1's shortcut, through scale or incomplete data.

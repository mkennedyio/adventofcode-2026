#!/usr/bin/env bash
# Runs every puzzle (days 1-12, puzzles 1 and 2) with decNN/input.txt as the input.
# Build first with: cargo build --release -p aoc26

cd "$(dirname "$0")" || exit 1
bin=./target/release/aoc26

if [ ! -x "$bin" ]; then
    echo "$bin not found; run: cargo build --release -p aoc26" >&2
    exit 1
fi

status=0
for day in $(seq 1 12); do
    dir=$(printf 'dec%02d' "$day")
    input="$dir/input.txt"
    for puzzle in 1 2; do
        echo "== day $day puzzle $puzzle =="
        if [ ! -f "$input" ]; then
            echo "skipped: $input not found" >&2
            status=1
            continue
        fi
        "$bin" -d "$day" -p "$puzzle" -i "$input" || status=1
    done
done
exit $status

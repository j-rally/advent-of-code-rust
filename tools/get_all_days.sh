#!/bin/bash
# Downloads every puzzle input and any answers you've already had accepted.
# Usage: AOC_SESSION=<session cookie> tools/get_all_days.sh
set -u
COOKIE="session=${AOC_SESSION:?set AOC_SESSION to your adventofcode.com session cookie}"
UA="User-Agent: github.com/jkryspin/advent-of-code-rust input fetcher"

for YEAR in $(seq 2015 2025); do
  MAX=25; [ "$YEAR" -ge 2025 ] && MAX=12
  mkdir -p "input/year$YEAR"
  for DAY in $(seq 1 $MAX); do
    DD=$(printf "%02d" "$DAY")
    INPUT="input/year$YEAR/day$DD.txt"
    if [ ! -s "$INPUT" ]; then
      curl -sf -H "$UA" -b "$COOKIE" -o "$INPUT" "https://adventofcode.com/$YEAR/day/$DAY/input" || echo "Failed $INPUT"
      sleep 1
    fi
    # Accepted answers appear on the puzzle page as "Your puzzle answer was <code>...</code>".
    curl -sf -H "$UA" -b "$COOKIE" "https://adventofcode.com/$YEAR/day/$DAY" \
      | grep -o 'Your puzzle answer was <code>[^<]*</code>' \
      | sed 's/.*<code>\(.*\)<\/code>/\1/' > "input/year$YEAR/day$DD.answer"
    sleep 1
  done
done

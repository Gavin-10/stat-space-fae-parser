#!/bin/sh
# generate-sample-inputs.sh: Generates small, medium, and large (up to ~10 MB) SpaceFae sample text files in .agents/scratch/samples/ for benchmarking and equivalence testing.
# Usage: sh .agents/scripts/generate-sample-inputs.sh
# Requires: POSIX sh, awk

set -eu

OUT_DIR=".agents/scratch/samples"
mkdir -p "$OUT_DIR"

generate_spacefae() {
  SECTIONS="$1"
  OUT_FILE="$2"
  awk -v sections="$SECTIONS" 'BEGIN {
    print "-[Some Head Author]-"
    print "-Sub author one, two, three-"
    print ""
    print "|The main title of the document|"
    print ""
    for (i = 1; i <= sections; i++) {
      printf "||Secondary Title %d|| `sec_%d`\n\n", i, i
      printf "|||Tertiary Title %d||| `tert_%d`\n\n", i, i
      printf "Standard paragraphs and sentences are just typed for section (%d).\nOne new line is not significant and {curly braces inside paragraphs} are allowed.\n[the title of the document %d : the author %d]\n\n", i, i, i
      if (i % 2 == 1) {
        printf "{optional list header %d : ordered} `list_%d`\n- some item %d\n- another item\n- third item\n[list reference doc %d : list author %d]\n\n", i, i, i, i, i
      } else {
        printf "{unordered} `list_%d`\n- unordered first item\n- unordered second item\n\n", i
      }
      printf "-> Point of reference to secondary title: `sec_%d`\n\n", i
      printf "-> Point of reference to list: `list_%d`\n", i
      if (i < sections) {
        printf "\n"
      }
    }
  }' > "$OUT_FILE"
}

echo "==> Generating SpaceFae text fixtures in $OUT_DIR..."
generate_spacefae 5 "$OUT_DIR/small.txt"
generate_spacefae 250 "$OUT_DIR/medium.txt"
generate_spacefae 15000 "$OUT_DIR/large.txt"

ls -lh "$OUT_DIR"

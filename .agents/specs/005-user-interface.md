# 005. User Interface

Status: draft
Depends on: 001-overview, 003-benchmarking-and-statistics, 004-file-io-and-commands

## Context

The SvelteKit + Tailwind CSS frontend provides an intuitive workspace for students and instructors to write or select text inputs, convert them to JSON, save files, and inspect side-by-side timing benchmarks and statistical distributions comparing the unoptimized and optimized parsers.

## Goals

- Provide an input workspace supporting manual text editing (with save-to-file) as well as file and directory selection.
- Display the parsed JSON output with syntax formatting and a one-click save to `.json`.
- Render a side-by-side comparison view of the unoptimized vs. optimized parser timings, including single-run duration, repeated benchmark statistics, and a visual chart/histogram of run times.

## Non-goals

- External heavy charting dependencies when lightweight SVG/Canvas charts in Svelte suffice.
- Multi-window management.

## Requirements

- `UI-01`: Provide an input panel where users can either type/edit raw text directly (and save that text to a file) or select a single file or directory to parse.
- `UI-02`: Provide controls to run the unoptimized parser, the optimized parser, or a comparative benchmark with a user-configurable number of iterations ($N$).
- `UI-03`: Display the resulting JSON output in a formatted preview pane with clear status/error messaging and an action to save the JSON output to disk.
- `UI-04`: Render a side-by-side comparison table showing unoptimized vs. optimized metrics: single-run execution time (ms / µs), mean, median, standard deviation, min/max, speedup factor, 95% confidence interval, and p-value.
- `UI-05`: Render a visual chart and histogram comparing the execution time distributions of the unoptimized and optimized parsers across repeated runs.
- `UI-06`: Ensure `npm run check` (`svelte-check`) passes with 0 TypeScript or Svelte errors.

## Done when

- All UI workflows (manual text edit & save, file/directory parse, JSON preview & save, side-by-side statistical summary, and timing histogram/chart) work end to end and `npm run check` passes.

## Open questions

- None.

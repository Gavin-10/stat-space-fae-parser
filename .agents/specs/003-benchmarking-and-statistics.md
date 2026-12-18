# 003. Benchmarking and Statistics

Status: draft
Depends on: 001-overview, 002-ast-and-parser-engine

## Context

Because `stat-final` is evaluated on comparing the execution time of the unoptimized and optimized parsers, the backend needs a high-precision timing harness and a statistical analysis module written in pure Rust (`std::time::Instant` and standard math).

## Goals

- Measure high-resolution execution times (in microseconds / milliseconds) for single runs and repeated benchmark runs of both parsers on the same input.
- Compute descriptive and comparative statistics (mean, median, standard deviation, min, max, speedup factor, confidence interval, and two-sample p-value / t-statistic) without external crates.
- Return raw per-iteration timings alongside summary statistics so the frontend can render side-by-side comparisons and histograms.

## Non-goals

- Using external benchmarking or statistical crates (such as `criterion`, `statrs`, or `rand`).
- Profiling OS-level hardware counters beyond wall-clock duration via `std::time::Instant`.

## Requirements

- `BMK-01`: Measure single-run and multi-run execution durations for `parse_unoptimized` and `parse_optimized` using `std::time::Instant`, recording each run in microseconds (`f64` milliseconds/microseconds).
- `BMK-02`: Support running a configurable number of repeated iterations ($N \ge 1$) on the active text input, file, or directory batch.
- `BMK-03`: Calculate descriptive statistics for each parser's run times in pure Rust: sample size ($N$), mean, median, sample standard deviation ($s$), minimum, and maximum.
- `BMK-04`: Calculate comparative statistics between the unoptimized and optimized runs in pure Rust: speedup ratio ($\text{mean}_{\text{unopt}} / \text{mean}_{\text{opt}}$ and percentage reduction), 95% confidence interval for the difference in means, Welch's two-sample t-statistic, degrees of freedom, and corresponding p-value approximation.
- `BMK-05`: Return the complete array of individual iteration timings for both parsers to drive visual histogram/distribution charts in the UI.
- `BMK-06`: Include unit tests (`cargo test`) verifying the accuracy of mean, median, standard deviation, confidence interval, and t-test calculations against known reference datasets.

## Done when

- Running a benchmark executes both parsers $N$ times, returns accurate per-run timings and summary statistics, and passes all statistical calculation unit tests.

## Open questions

- Default and maximum iteration counts ($N$) in the UI (assumed default $N = 30$ runs for statistically meaningful t-tests, configurable by the user).

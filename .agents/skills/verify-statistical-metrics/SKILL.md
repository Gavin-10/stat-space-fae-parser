---
name: verify-statistical-metrics
description: Implement or audit pure-Rust descriptive and comparative statistics (mean, median, std dev, speedup, 95% CI, Welch's t-test, p-value) against known reference datasets.
---

# Verify Statistical Metrics

Serves `.agents/specs/001-overview.md` (`OVR-02`) and `.agents/specs/003-benchmarking-and-statistics.md` (`BMK-01` through `BMK-06`).

## Steps

1. **Check pure-Rust implementation (`BMK-03`, `BMK-04`)**:
   - Confirm no external crates (`statrs`, `criterion`, `rand`) are used in `src-tauri/Cargo.toml`.
   - Descriptive metrics for sample timings $x_1, \dots, x_N$:
     - Sample size $N$, minimum, maximum.
     - Mean $\bar{x} = \frac{1}{N}\sum_{i=1}^N x_i$.
     - Median from sorted copy (average of two middle elements when $N$ is even).
     - Sample standard deviation $s = \sqrt{\frac{1}{N-1}\sum_{i=1}^N (x_i - \bar{x})^2}$ for $N > 1$ (0.0 when $N \le 1$).
   - Comparative metrics between unoptimized ($U$) and optimized ($O$):
     - Speedup factor $\bar{x}_U / \bar{x}_O$ and percentage time reduction $\frac{\bar{x}_U - \bar{x}_O}{\bar{x}_U} \times 100\%$.
     - Standard error of difference $SE = \sqrt{\frac{s_U^2}{N_U} + \frac{s_O^2}{N_O}}$.
     - Welch's t-statistic $t = \frac{\bar{x}_U - \bar{x}_O}{SE}$.
     - Welch–Satterthwaite degrees of freedom $\nu = \frac{(s_U^2/N_U + s_O^2/N_O)^2}{\frac{(s_U^2/N_U)^2}{N_U - 1} + \frac{(s_O^2/N_O)^2}{N_O - 1}}$.
     - Two-sided 95% confidence interval $(\bar{x}_U - \bar{x}_O) \pm t_{0.975, \nu} \cdot SE$ and two-tailed $p$-value approximation using pure-Rust numerical approximation of the Student's $t$ cumulative distribution function (incomplete beta function).
2. **Test against reference values (`BMK-06`)**:
   - Add unit tests in `src-tauri/src/` with known fixed timing arrays and assert that mean, median, $s$, $t$-statistic, degrees of freedom, 95% CI bounds, and $p$-value match pre-calculated textbook values within floating-point tolerance (`1e-4`).
   - Test edge cases: $N = 1$, identical samples ($s = 0$), and heavily skewed samples.
3. **Run verification**:
   - Run `cargo test --manifest-path src-tauri/Cargo.toml` or `sh .agents/scripts/check-all.sh`.

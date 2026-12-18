// Implements: BMK-01, BMK-02, BMK-03, BMK-04, BMK-05, BMK-06, OVR-02
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::AST::SpaceFaeFile;
use crate::parser::{ParseError, parse_optimized, parse_unoptimized};

/// Default number of benchmark iterations when `0` or `None` is provided (`BMK-02`).
pub const DEFAULT_ITERATIONS: usize = 30;

/// Descriptive statistics for a parser's execution timings in microseconds (`BMK-03`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DescriptiveStats {
    pub count: usize,
    pub mean_us: f64,
    pub median_us: f64,
    pub std_dev_us: f64,
    pub min_us: f64,
    pub max_us: f64,
    pub total_us: f64,
}

/// Comparative statistics between unoptimized and optimized parser runs (`BMK-04`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparativeStats {
    pub speedup_ratio: f64,
    pub percent_reduction: f64,
    pub mean_diff_us: f64,
    pub ci_95_low_us: f64,
    pub ci_95_high_us: f64,
    pub t_statistic: f64,
    pub degrees_of_freedom: f64,
    pub p_value: f64,
}

/// Complete benchmark payload containing raw per-iteration timings and statistical summaries (`BMK-01`..`BMK-05`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkComparison {
    pub iterations: usize,
    pub unoptimized_timings_us: Vec<f64>,
    pub optimized_timings_us: Vec<f64>,
    pub unoptimized_stats: DescriptiveStats,
    pub optimized_stats: DescriptiveStats,
    pub comparison: ComparativeStats,
}

/// Computes descriptive statistics for a slice of timings in microseconds (`BMK-03`).
///
/// Uses Bessel's correction ($N - 1$) for sample standard deviation when $N > 1$,
/// and returns `0.0` when $N \le 1$.
pub fn compute_descriptive_stats(samples: &[f64]) -> DescriptiveStats {
    let count = samples.len();
    if count == 0 {
        return DescriptiveStats {
            count: 0,
            mean_us: 0.0,
            median_us: 0.0,
            std_dev_us: 0.0,
            min_us: 0.0,
            max_us: 0.0,
            total_us: 0.0,
        };
    }

    let mut sorted: Vec<f64> = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let total_us: f64 = samples.iter().sum();
    let mean_us = total_us / (count as f64);

    let median_us = if count % 2 == 1 {
        sorted[count / 2]
    } else {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    };

    let min_us = sorted[0];
    let max_us = sorted[count - 1];

    let std_dev_us = if count > 1 {
        let sum_sq_diff: f64 = samples
            .iter()
            .map(|&x| {
                let d = x - mean_us;
                d * d
            })
            .sum();
        (sum_sq_diff / ((count - 1) as f64)).sqrt()
    } else {
        0.0
    };

    DescriptiveStats {
        count,
        mean_us,
        median_us,
        std_dev_us,
        min_us,
        max_us,
        total_us,
    }
}

/// Computes comparative statistics between unoptimized and optimized timings (`BMK-04`).
///
/// Includes speedup ratio, percent reduction, Welch's two-sample t-statistic,
/// Welch-Satterthwaite degrees of freedom, 95% confidence interval for the
/// difference in means ($\bar{x}_{\text{unopt}} - \bar{x}_{\text{opt}}$), and
/// two-tailed p-value computed in pure Rust.
pub fn compute_comparative_stats(
    unopt: &DescriptiveStats,
    opt: &DescriptiveStats,
) -> ComparativeStats {
    let mean_diff_us = unopt.mean_us - opt.mean_us;

    let speedup_ratio = if opt.mean_us > 0.0 {
        unopt.mean_us / opt.mean_us
    } else {
        1.0
    };

    let percent_reduction = if unopt.mean_us > 0.0 {
        (mean_diff_us / unopt.mean_us) * 100.0
    } else {
        0.0
    };

    let n1 = unopt.count as f64;
    let n2 = opt.count as f64;

    if unopt.count < 2 || opt.count < 2 {
        return ComparativeStats {
            speedup_ratio,
            percent_reduction,
            mean_diff_us,
            ci_95_low_us: mean_diff_us,
            ci_95_high_us: mean_diff_us,
            t_statistic: 0.0,
            degrees_of_freedom: 0.0,
            p_value: 1.0,
        };
    }

    let v1 = (unopt.std_dev_us * unopt.std_dev_us) / n1;
    let v2 = (opt.std_dev_us * opt.std_dev_us) / n2;
    let se_sq = v1 + v2;
    let se = se_sq.sqrt();

    if se <= 0.0 {
        let (t_statistic, p_value) = if mean_diff_us.abs() <= f64::EPSILON {
            (0.0, 1.0)
        } else {
            (mean_diff_us.signum() * 1e9, 0.0)
        };
        let df = (n1 + n2 - 2.0).max(1.0);
        return ComparativeStats {
            speedup_ratio,
            percent_reduction,
            mean_diff_us,
            ci_95_low_us: mean_diff_us,
            ci_95_high_us: mean_diff_us,
            t_statistic,
            degrees_of_freedom: df,
            p_value,
        };
    }

    let t_statistic = mean_diff_us / se;

    // Welch-Satterthwaite degrees of freedom
    let denom = (v1 * v1) / (n1 - 1.0) + (v2 * v2) / (n2 - 1.0);
    let degrees_of_freedom = if denom > 0.0 {
        (se_sq * se_sq) / denom
    } else {
        (n1 + n2 - 2.0).max(1.0)
    };

    let p_value = student_t_two_tailed_p_value(t_statistic, degrees_of_freedom);
    let t_crit = student_t_critical_95(degrees_of_freedom);
    let margin = t_crit * se;
    let ci_95_low_us = mean_diff_us - margin;
    let ci_95_high_us = mean_diff_us + margin;

    ComparativeStats {
        speedup_ratio,
        percent_reduction,
        mean_diff_us,
        ci_95_low_us,
        ci_95_high_us,
        t_statistic,
        degrees_of_freedom,
        p_value,
    }
}

/// Builds a `BenchmarkComparison` directly from raw unoptimized and optimized timing vectors (`BMK-03`, `BMK-04`, `BMK-05`).
pub fn build_benchmark_comparison(
    unoptimized_timings_us: Vec<f64>,
    optimized_timings_us: Vec<f64>,
) -> BenchmarkComparison {
    let iterations = unoptimized_timings_us.len().max(optimized_timings_us.len());
    let unoptimized_stats = compute_descriptive_stats(&unoptimized_timings_us);
    let optimized_stats = compute_descriptive_stats(&optimized_timings_us);
    let comparison = compute_comparative_stats(&unoptimized_stats, &optimized_stats);

    BenchmarkComparison {
        iterations,
        unoptimized_timings_us,
        optimized_timings_us,
        unoptimized_stats,
        optimized_stats,
        comparison,
    }
}

/// Runs both `parse_unoptimized` and `parse_optimized` for `iterations` runs (`BMK-01`, `BMK-02`, `PAR-06`),
/// measuring each execution duration cleanly with `std::time::Instant` and verifying AST equivalence.
pub fn run_parser_benchmark(
    bytes: &[u8],
    iterations: usize,
) -> Result<(SpaceFaeFile, String, BenchmarkComparison), ParseError> {
    let n = if iterations == 0 {
        DEFAULT_ITERATIONS
    } else {
        iterations
    };

    let mut unoptimized_timings_us = Vec::with_capacity(n);
    let mut optimized_timings_us = Vec::with_capacity(n);
    let mut final_ast: Option<SpaceFaeFile> = None;

    for _ in 0..n {
        let unopt_input = bytes.to_vec();
        let start_unopt = Instant::now();
        let unopt_ast = parse_unoptimized(unopt_input)?;
        let elapsed_unopt_us = start_unopt.elapsed().as_nanos() as f64 / 1000.0;
        unoptimized_timings_us.push(elapsed_unopt_us);

        let opt_input = bytes.to_vec();
        let start_opt = Instant::now();
        let opt_ast = parse_optimized(opt_input)?;
        let elapsed_opt_us = start_opt.elapsed().as_nanos() as f64 / 1000.0;
        optimized_timings_us.push(elapsed_opt_us);

        // Enforce 100% AST equivalence between unoptimized and optimized parsers (PAR-06).
        if unopt_ast != opt_ast {
            return Err(ParseError::new(
                1,
                1,
                "Parser equivalence failure: unoptimized and optimized ASTs diverged",
            ));
        }

        if final_ast.is_none() {
            final_ast = Some(opt_ast);
        }
    }

    let ast = final_ast.expect("iterations is at least 1");
    let json = serde_json::to_string_pretty(&ast)
        .map_err(|e| ParseError::new(1, 1, format!("JSON serialization error: {}", e)))?;
    let benchmark = build_benchmark_comparison(unoptimized_timings_us, optimized_timings_us);

    Ok((ast, json, benchmark))
}

// ============================================================================
// Pure-Rust Student's t-distribution & Regularized Incomplete Beta Function
// ============================================================================

/// Lanczos approximation for $\ln \Gamma(z)$ in pure Rust.
fn ln_gamma(z: f64) -> f64 {
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];

    if z < 0.5 {
        std::f64::consts::PI.ln()
            - (std::f64::consts::PI * z).sin().ln()
            - ln_gamma(1.0 - z)
    } else {
        let z_shifted = z - 1.0;
        let mut x = COEFFS[0];
        for (i, &c) in COEFFS.iter().enumerate().skip(1) {
            x += c / (z_shifted + (i as f64));
        }
        let t = z_shifted + 7.5;
        0.5 * (2.0 * std::f64::consts::PI).ln() + (z_shifted + 0.5) * t.ln() - t + x.ln()
    }
}

/// Lentz's continued fraction algorithm for the regularized incomplete beta function $I_x(a, b)$.
fn betacf(a: f64, b: f64, x: f64) -> f64 {
    const MAX_IT: usize = 200;
    const EPS: f64 = 3.0e-12;
    const FPMIN: f64 = 1.0e-30;

    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;

    for m in 1..=MAX_IT {
        let m_f = m as f64;
        let m2 = 2.0 * m_f;

        let aa_even = m_f * (b - m_f) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa_even * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa_even / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;

        let aa_odd = -(a + m_f) * (qab + m_f) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa_odd * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa_odd / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;

        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

/// Regularized incomplete beta function $I_x(a, b)$.
pub fn regularized_incomplete_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }

    let ln_beta = ln_gamma(a) + ln_gamma(b) - ln_gamma(a + b);
    let bt = (a * x.ln() + b * (1.0 - x).ln() - ln_beta).exp();

    if x < (a + 1.0) / (a + b + 2.0) {
        bt * betacf(a, b, x) / a
    } else {
        1.0 - bt * betacf(b, a, 1.0 - x) / b
    }
}

/// Two-tailed p-value for Student's t-distribution with `df` degrees of freedom (`BMK-04`).
///
/// Uses the exact identity $p = I_{\frac{\nu}{\nu + t^2}}\left(\frac{\nu}{2}, \frac{1}{2}\right)$.
pub fn student_t_two_tailed_p_value(t_stat: f64, df: f64) -> f64 {
    if df <= 0.0 || !t_stat.is_finite() || !df.is_finite() {
        return 1.0;
    }
    let t2 = t_stat * t_stat;
    let x = df / (df + t2);
    regularized_incomplete_beta(x, 0.5 * df, 0.5).clamp(0.0, 1.0)
}

/// Critical value $t_{0.975, \nu}$ for a two-sided 95% confidence interval (`BMK-04`),
/// solved by bisecting `student_t_two_tailed_p_value(t, df) == 0.05`.
pub fn student_t_critical_95(df: f64) -> f64 {
    if df <= 0.0 || !df.is_finite() {
        return 1.959963984540054;
    }
    let target_p = 0.05;
    let mut low = 1.95;
    let mut high = if df < 2.0 { 20.0 } else { 15.0 };

    // Expand upper bound if df is very close to 1.0 (where t_crit = 12.706)
    while student_t_two_tailed_p_value(high, df) > target_p && high < 1e6 {
        high *= 2.0;
    }

    for _ in 0..64 {
        let mid = 0.5 * (low + high);
        let p = student_t_two_tailed_p_value(mid, df);
        if p > target_p {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (low + high)
}

#[cfg(test)]
mod tests {
    // Implements: BMK-01, BMK-02, BMK-03, BMK-04, BMK-05, BMK-06
    use super::*;
    use crate::parser::sample_spacefae_document;

    #[test]
    fn test_descriptive_stats_known_dataset_odd_and_even() {
        // Odd dataset: [10.0, 20.0, 30.0, 40.0, 50.0]
        // Mean = 30.0, Median = 30.0, Sample Variance = 250.0, Sample StdDev = sqrt(250) ≈ 15.8113883008
        let odd_samples = [30.0, 10.0, 50.0, 20.0, 40.0];
        let odd_stats = compute_descriptive_stats(&odd_samples);
        assert_eq!(odd_stats.count, 5);
        assert!((odd_stats.mean_us - 30.0).abs() < 1e-9);
        assert!((odd_stats.median_us - 30.0).abs() < 1e-9);
        assert!((odd_stats.std_dev_us - 250.0_f64.sqrt()).abs() < 1e-9);
        assert!((odd_stats.min_us - 10.0).abs() < 1e-9);
        assert!((odd_stats.max_us - 50.0).abs() < 1e-9);
        assert!((odd_stats.total_us - 150.0).abs() < 1e-9);

        // Even dataset: [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]
        // Mean = 5.0, Median = (4.0 + 5.0)/2 = 4.5
        // Sum of squared diffs = 9 + 1 + 1 + 1 + 0 + 0 + 4 + 16 = 32
        // Sample variance (N-1 = 7) = 32 / 7 ≈ 4.57142857, s ≈ 2.138089935
        let even_samples = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        let even_stats = compute_descriptive_stats(&even_samples);
        assert_eq!(even_stats.count, 8);
        assert!((even_stats.mean_us - 5.0).abs() < 1e-9);
        assert!((even_stats.median_us - 4.5).abs() < 1e-9);
        assert!((even_stats.std_dev_us - (32.0 / 7.0_f64).sqrt()).abs() < 1e-9);
        assert!((even_stats.min_us - 2.0).abs() < 1e-9);
        assert!((even_stats.max_us - 9.0).abs() < 1e-9);
    }

    #[test]
    fn test_comparative_stats_welch_t_test_reference_dataset() {
        // Reference two-sample dataset:
        // Unoptimized timings (us): [100, 102, 98, 104, 96, 101, 99, 103, 97, 100]
        //   N1 = 10, mean1 = 100.0, sum_sq1 = 60.0, s1^2 = 60/9 = 6.6666667, s1 = 2.581988897
        // Optimized timings (us):   [40, 42, 39, 41, 38, 40, 41, 39, 40, 40]
        //   N2 = 10, mean2 = 40.0, sum_sq2 = 12.0, s2^2 = 12/9 = 1.3333333, s2 = 1.154700538
        //
        // Expected values:
        //   mean_diff = 60.0
        //   speedup_ratio = 100.0 / 40.0 = 2.5
        //   percent_reduction = (60.0 / 100.0) * 100 = 60.0%
        //   v1 = s1^2 / 10 = 0.666666667
        //   v2 = s2^2 / 10 = 0.133333333
        //   SE = sqrt(0.8) ≈ 0.894427191
        //   t_statistic = 60.0 / sqrt(0.8) ≈ 67.082039325
        //   df = 0.8^2 / ((0.6666667^2 / 9) + (0.1333333^2 / 9)) = 0.64 / (0.4622222 / 9) = 12.46153846
        //   t_crit(0.975, df=12.4615) ≈ 2.1709
        //   CI 95% = 60.0 ± 2.1709 * 0.894427 ≈ [58.058, 61.942]
        //   p_value ≈ 0.0 (< 1e-12)
        let unopt = [
            100.0, 102.0, 98.0, 104.0, 96.0, 101.0, 99.0, 103.0, 97.0, 100.0,
        ];
        let opt = [40.0, 42.0, 39.0, 41.0, 38.0, 40.0, 41.0, 39.0, 40.0, 40.0];

        let unopt_stats = compute_descriptive_stats(&unopt);
        let opt_stats = compute_descriptive_stats(&opt);
        let comp = compute_comparative_stats(&unopt_stats, &opt_stats);

        assert!((comp.speedup_ratio - 2.5).abs() < 1e-6);
        assert!((comp.percent_reduction - 60.0).abs() < 1e-6);
        assert!((comp.mean_diff_us - 60.0).abs() < 1e-6);
        assert!((comp.t_statistic - 67.0820393).abs() < 1e-3);
        assert!((comp.degrees_of_freedom - 12.4615385).abs() < 1e-3);
        assert!((comp.ci_95_low_us - 58.058).abs() < 1e-2);
        assert!((comp.ci_95_high_us - 61.942).abs() < 1e-2);
        assert!(comp.p_value < 1e-10);
    }

    #[test]
    fn test_student_t_p_value_and_critical_value_textbook_points() {
        // For df = 10, t = 2.22813885 -> two-tailed p = 0.05
        let p_10 = student_t_two_tailed_p_value(2.22813885, 10.0);
        assert!((p_10 - 0.05).abs() < 1e-4);

        let crit_10 = student_t_critical_95(10.0);
        assert!((crit_10 - 2.22813885).abs() < 1e-3);

        // For df = 20, t = 2.08596345 -> two-tailed p = 0.05
        let p_20 = student_t_two_tailed_p_value(2.08596345, 20.0);
        assert!((p_20 - 0.05).abs() < 1e-4);

        let crit_20 = student_t_critical_95(20.0);
        assert!((crit_20 - 2.08596345).abs() < 1e-3);

        // Moderate t-value check: df = 5, t = 1.475884 -> two-tailed p = 0.20
        let p_5 = student_t_two_tailed_p_value(1.475884, 5.0);
        assert!((p_5 - 0.20).abs() < 1e-4);
    }

    #[test]
    fn test_edge_cases_n1_and_zero_variance() {
        // N = 1 edge case
        let single_unopt = compute_descriptive_stats(&[120.0]);
        let single_opt = compute_descriptive_stats(&[30.0]);
        assert_eq!(single_unopt.std_dev_us, 0.0);
        let comp_n1 = compute_comparative_stats(&single_unopt, &single_opt);
        assert!((comp_n1.speedup_ratio - 4.0).abs() < 1e-6);
        assert!((comp_n1.percent_reduction - 75.0).abs() < 1e-6);
        assert_eq!(comp_n1.p_value, 1.0);

        // Zero variance edge case (identical timings within each sample)
        let const_unopt = compute_descriptive_stats(&[50.0, 50.0, 50.0, 50.0]);
        let const_opt = compute_descriptive_stats(&[25.0, 25.0, 25.0, 25.0]);
        assert_eq!(const_unopt.std_dev_us, 0.0);
        assert_eq!(const_opt.std_dev_us, 0.0);
        let comp_zero_var = compute_comparative_stats(&const_unopt, &const_opt);
        assert!((comp_zero_var.speedup_ratio - 2.0).abs() < 1e-6);
        assert_eq!(comp_zero_var.p_value, 0.0);
    }

    #[test]
    fn test_run_parser_benchmark_executes_and_verifies_equivalence() {
        let doc = sample_spacefae_document();
        let (ast, json, bench) =
            run_parser_benchmark(doc.as_bytes(), 10).expect("benchmark should succeed");

        assert_eq!(ast.head_author, "Some Head Author");
        assert!(json.contains("\"head_author\": \"Some Head Author\""));
        assert_eq!(bench.iterations, 10);
        assert_eq!(bench.unoptimized_timings_us.len(), 10);
        assert_eq!(bench.optimized_timings_us.len(), 10);
        assert_eq!(bench.unoptimized_stats.count, 10);
        assert_eq!(bench.optimized_stats.count, 10);
        assert!(bench.unoptimized_stats.mean_us > 0.0);
        assert!(bench.optimized_stats.mean_us > 0.0);
    }
}

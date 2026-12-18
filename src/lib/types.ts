// Implements: UI-01, UI-02, UI-03, UI-04, UI-05
export type TabId =
  | "documentation"
  | "parse-single"
  | "parse-many"
  | "files"
  | "results";

export interface Link {
  title: string;
  author: string;
}

export interface Title {
  text: string;
  reference_id: string | null;
}

export interface Par {
  text: string;
  link: Link | null;
}

export interface Ls {
  ordered: boolean;
  title: string | null;
  items: string[];
  link: Link | null;
  reference_id: string | null;
}

export interface Ref {
  text: string;
  reference_id: string;
}

export type BodyItem =
  | { SecondaryTitle: Title }
  | { TertiaryTitle: Title }
  | { Paragraph: Par }
  | { List: Ls }
  | { Reference: Ref };

export interface SpaceFaeFile {
  head_author: string;
  other_authors: string[];
  title: string;
  body: BodyItem[];
}

export interface DescriptiveStats {
  count: number;
  mean_us: number;
  median_us: number;
  std_dev_us: number;
  min_us: number;
  max_us: number;
  total_us: number;
}

export interface ComparativeStats {
  speedup_ratio: number;
  percent_reduction: number;
  mean_diff_us: number;
  ci_95_low_us: number;
  ci_95_high_us: number;
  t_statistic: number;
  degrees_of_freedom: number;
  p_value: number;
}

export interface BenchmarkComparison {
  iterations: number;
  unoptimized_timings_us: number[];
  optimized_timings_us: number[];
  unoptimized_stats: DescriptiveStats;
  optimized_stats: DescriptiveStats;
  comparison: ComparativeStats;
}

export interface ParsedDocumentResult {
  name: string;
  source_path: string | null;
  size_bytes: number;
  ast: SpaceFaeFile;
  json: string;
  unoptimized_single_us: number;
  optimized_single_us: number;
  benchmark: BenchmarkComparison;
}

export interface FileParseError {
  name: string;
  message: string;
}

export interface BatchParseResult {
  files: ParsedDocumentResult[];
  errors: FileParseError[];
  aggregate_benchmark: BenchmarkComparison;
}

export interface FileInputPayload {
  name: string;
  content: string;
}

export interface LatestBenchmarkRecord {
  label: string;
  timestamp: string;
  isBatch: boolean;
  aggregateBenchmark: BenchmarkComparison;
  files: ParsedDocumentResult[];
}

export const MAX_INPUT_BYTES = 10 * 1024 * 1024; // 10 MB

export const DEFAULT_SAMPLE_DOCUMENT = [
  "-[Some Head Author]-",
  "-Sub author one, two, three-",
  "",
  "|The main title of the document|",
  "",
  "||Secondary title|| `reference id`",
  "",
  "|||Tertiary title|||",
  "",
  "Standard paragraphs and sentences are just typed.",
  "One new line is not significant",
  "{also because returns are significant, curly braces inside paragraphs should be fine}",
  "[the title of the document : the author]",
  "",
  "{optional list header : ordered} `reference id 2`",
  "- some item",
  "- another item",
  "[list source document : list author]",
  "",
  "-> The last type of element is a point of reference: `reference id`",
].join("\n");

export function formatUs(us: number): string {
  if (!Number.isFinite(us)) return "0.00 µs";
  if (Math.abs(us) >= 1000) {
    return `${us.toFixed(2)} µs (${(us / 1000).toFixed(3)} ms)`;
  }
  return `${us.toFixed(2)} µs`;
}

export function formatUsShort(us: number): string {
  if (!Number.isFinite(us)) return "0.00 µs";
  if (Math.abs(us) >= 1000) {
    return `${(us / 1000).toFixed(2)} ms`;
  }
  return `${us.toFixed(2)} µs`;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function formatPValue(p: number): string {
  if (!Number.isFinite(p)) return "1.0000";
  if (p < 0.0001) return p.toExponential(3);
  return p.toFixed(4);
}

// Implements: FIO-01, FIO-02, FIO-03, FIO-04, FIO-05, OVR-02, OVR-03
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::AST::SpaceFaeFile;
use crate::parser::{MAX_INPUT_BYTES, sample_spacefae_document};
use crate::stats::{
    BenchmarkComparison, DEFAULT_ITERATIONS, build_benchmark_comparison, run_parser_benchmark,
};

/// Result of parsing and benchmarking a single SpaceFae document (`FIO-01`, `FIO-03`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedDocumentResult {
    pub name: String,
    pub source_path: Option<String>,
    pub size_bytes: usize,
    pub ast: SpaceFaeFile,
    pub json: String,
    pub unoptimized_single_us: f64,
    pub optimized_single_us: f64,
    pub benchmark: BenchmarkComparison,
}

/// Structured per-file error reported during batch parsing (`FIO-05`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileParseError {
    pub name: String,
    pub message: String,
}

/// Result of parsing a batch of files or a directory (`FIO-03`, `FIO-05`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchParseResult {
    pub files: Vec<ParsedDocumentResult>,
    pub errors: Vec<FileParseError>,
    pub aggregate_benchmark: BenchmarkComparison,
}

/// Input payload from the frontend for browser-uploaded or dropped files (`FIO-01`, `FIO-03`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileInputPayload {
    pub name: String,
    pub content: String,
}

fn resolve_iterations(iterations: Option<usize>) -> usize {
    match iterations {
        Some(n) if n >= 1 => n,
        _ => DEFAULT_ITERATIONS,
    }
}

fn parse_bytes_to_document(
    name: String,
    source_path: Option<String>,
    bytes: &[u8],
    iterations: usize,
) -> Result<ParsedDocumentResult, String> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(format!(
            "File '{}' ({} bytes) exceeds the 10 MB maximum limit ({} bytes)",
            name,
            bytes.len(),
            MAX_INPUT_BYTES
        ));
    }

    let (ast, json, benchmark) =
        run_parser_benchmark(bytes, iterations).map_err(|e| e.to_string())?;

    let unoptimized_single_us = benchmark
        .unoptimized_timings_us
        .first()
        .copied()
        .unwrap_or(0.0);
    let optimized_single_us = benchmark
        .optimized_timings_us
        .first()
        .copied()
        .unwrap_or(0.0);

    Ok(ParsedDocumentResult {
        name,
        source_path,
        size_bytes: bytes.len(),
        ast,
        json,
        unoptimized_single_us,
        optimized_single_us,
        benchmark,
    })
}

/// Aggregates timings across multiple `ParsedDocumentResult` entries (`BMK-02`, `BMK-05`).
///
/// Sums per-iteration timings across all files in the batch so that iteration `i`
/// represents the total batch parsing time on iteration `i`.
fn aggregate_batch_benchmarks(
    files: &[ParsedDocumentResult],
    iterations: usize,
) -> BenchmarkComparison {
    if files.is_empty() {
        return build_benchmark_comparison(Vec::new(), Vec::new());
    }

    let n = iterations.max(1);
    let mut agg_unopt = vec![0.0_f64; n];
    let mut agg_opt = vec![0.0_f64; n];

    for file in files {
        for (i, &t) in file
            .benchmark
            .unoptimized_timings_us
            .iter()
            .take(n)
            .enumerate()
        {
            agg_unopt[i] += t;
        }
        for (i, &t) in file
            .benchmark
            .optimized_timings_us
            .iter()
            .take(n)
            .enumerate()
        {
            agg_opt[i] += t;
        }
    }

    build_benchmark_comparison(agg_unopt, agg_opt)
}

/// Checks whether a directory entry path is a candidate SpaceFae text file.
fn is_candidate_text_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    if let Some(file_name) = path.file_name().and_then(|s| s.to_str())
        && file_name.starts_with('.')
    {
        return false;
    }
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => matches!(
            ext.to_ascii_lowercase().as_str(),
            "txt" | "sfae" | "fae" | "sf" | "md"
        ),
        None => true,
    }
}

/// Parses a single raw text document from the UI editor (`FIO-01`).
#[tauri::command]
pub fn parse_single_text(
    name: Option<String>,
    content: String,
    iterations: Option<usize>,
) -> Result<ParsedDocumentResult, String> {
    let doc_name = name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "untitled.sfae".to_string());
    let n = resolve_iterations(iterations);
    parse_bytes_to_document(doc_name, None, content.as_bytes(), n)
}

/// Parses multiple text payloads uploaded or dropped in the UI (`FIO-01`, `FIO-03`, `FIO-05`).
#[tauri::command]
pub fn parse_many_texts(
    files: Vec<FileInputPayload>,
    iterations: Option<usize>,
) -> Result<BatchParseResult, String> {
    if files.is_empty() {
        return Err("No files provided to parse.".to_string());
    }

    let n = resolve_iterations(iterations);
    let mut parsed_files = Vec::new();
    let mut errors = Vec::new();

    for item in files {
        let doc_name = if item.name.trim().is_empty() {
            "unnamed.sfae".to_string()
        } else {
            item.name.clone()
        };
        match parse_bytes_to_document(doc_name.clone(), None, item.content.as_bytes(), n) {
            Ok(res) => parsed_files.push(res),
            Err(err_msg) => errors.push(FileParseError {
                name: doc_name,
                message: err_msg,
            }),
        }
    }

    let aggregate_benchmark = aggregate_batch_benchmarks(&parsed_files, n);
    Ok(BatchParseResult {
        files: parsed_files,
        errors,
        aggregate_benchmark,
    })
}

/// Loads and parses a single local text file or all target text files within a local directory (`FIO-03`, `FIO-05`).
#[tauri::command]
pub fn parse_path(path: String, iterations: Option<usize>) -> Result<BatchParseResult, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("File or directory path cannot be empty.".to_string());
    }

    let target_path = Path::new(trimmed);
    if !target_path.exists() {
        return Err(format!("Path does not exist: '{}'", trimmed));
    }

    let n = resolve_iterations(iterations);

    if target_path.is_file() {
        let meta = fs::metadata(target_path)
            .map_err(|e| format!("Failed to read metadata for '{}': {}", trimmed, e))?;
        if meta.len() > (MAX_INPUT_BYTES as u64) {
            return Err(format!(
                "File '{}' ({} bytes) exceeds the 10 MB maximum limit ({} bytes)",
                trimmed,
                meta.len(),
                MAX_INPUT_BYTES
            ));
        }

        let bytes =
            fs::read(target_path).map_err(|e| format!("Failed to read '{}': {}", trimmed, e))?;
        let file_name = target_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(trimmed)
            .to_string();

        let parsed = parse_bytes_to_document(
            file_name,
            Some(target_path.to_string_lossy().into_owned()),
            &bytes,
            n,
        )?;
        let aggregate_benchmark = parsed.benchmark.clone();
        return Ok(BatchParseResult {
            files: vec![parsed],
            errors: Vec::new(),
            aggregate_benchmark,
        });
    }

    if target_path.is_dir() {
        let read_dir = fs::read_dir(target_path)
            .map_err(|e| format!("Failed to read directory '{}': {}", trimmed, e))?;

        let mut candidate_paths = Vec::new();
        for entry_res in read_dir {
            let entry =
                entry_res.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let entry_path = entry.path();
            if is_candidate_text_file(&entry_path) {
                candidate_paths.push(entry_path);
            }
        }

        candidate_paths.sort();

        if candidate_paths.is_empty() {
            return Err(format!(
                "No candidate text files (.txt, .sfae) found in directory '{}'",
                trimmed
            ));
        }

        let mut parsed_files = Vec::new();
        let mut errors = Vec::new();

        for file_path in candidate_paths {
            let display_name = file_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string();
            let full_path_str = file_path.to_string_lossy().into_owned();

            let meta = match fs::metadata(&file_path) {
                Ok(m) => m,
                Err(e) => {
                    errors.push(FileParseError {
                        name: display_name,
                        message: format!("Failed to read file metadata: {}", e),
                    });
                    continue;
                }
            };

            if meta.len() > (MAX_INPUT_BYTES as u64) {
                errors.push(FileParseError {
                    name: display_name,
                    message: format!(
                        "File size ({} bytes) exceeds the 10 MB maximum limit ({} bytes)",
                        meta.len(),
                        MAX_INPUT_BYTES
                    ),
                });
                continue;
            }

            let bytes = match fs::read(&file_path) {
                Ok(b) => b,
                Err(e) => {
                    errors.push(FileParseError {
                        name: display_name,
                        message: format!("Failed to read file: {}", e),
                    });
                    continue;
                }
            };

            match parse_bytes_to_document(display_name.clone(), Some(full_path_str), &bytes, n) {
                Ok(res) => parsed_files.push(res),
                Err(err_msg) => errors.push(FileParseError {
                    name: display_name,
                    message: err_msg,
                }),
            }
        }

        let aggregate_benchmark = aggregate_batch_benchmarks(&parsed_files, n);
        return Ok(BatchParseResult {
            files: parsed_files,
            errors,
            aggregate_benchmark,
        });
    }

    Err(format!(
        "Path '{}' is neither a regular file nor a directory.",
        trimmed
    ))
}

/// Saves raw text or generated JSON content to a local file path (`FIO-02`, `FIO-04`, `FIO-05`).
#[tauri::command]
pub fn save_text_file(path: String, content: String) -> Result<String, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Destination file path cannot be empty.".to_string());
    }

    if content.len() > MAX_INPUT_BYTES {
        return Err(format!(
            "Content size ({} bytes) exceeds the 10 MB maximum limit ({} bytes)",
            content.len(),
            MAX_INPUT_BYTES
        ));
    }

    let dest_path = Path::new(trimmed);
    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty()
        && !parent.exists()
    {
        fs::create_dir_all(parent).map_err(|e| {
            format!(
                "Failed to create parent directory '{}': {}",
                parent.display(),
                e
            )
        })?;
    }

    fs::write(dest_path, content.as_bytes())
        .map_err(|e| format!("Failed to write file '{}': {}", trimmed, e))?;

    Ok(dest_path.to_string_lossy().into_owned())
}

/// Returns a sample valid SpaceFae document for quick testing in the UI (`FIO-01`).
#[tauri::command]
pub fn get_sample_document() -> String {
    sample_spacefae_document()
}

#[cfg(test)]
mod tests {
    // Implements: FIO-01, FIO-02, FIO-03, FIO-04, FIO-05
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_parse_single_text_and_sample_document() {
        let sample = get_sample_document();
        let res = parse_single_text(Some("sample.sfae".to_string()), sample, Some(5))
            .expect("parse_single_text should succeed on sample document");

        assert_eq!(res.name, "sample.sfae");
        assert_eq!(res.ast.head_author, "Some Head Author");
        assert_eq!(res.benchmark.iterations, 5);
        assert!(res.unoptimized_single_us > 0.0);
        assert!(res.optimized_single_us > 0.0);
    }

    #[test]
    fn test_parse_many_texts_with_valid_and_invalid_entries() {
        let valid = get_sample_document();
        let invalid = "Not a valid head author\n|Title|".to_string();

        let batch = parse_many_texts(
            vec![
                FileInputPayload {
                    name: "valid_1.sfae".to_string(),
                    content: valid.clone(),
                },
                FileInputPayload {
                    name: "bad.sfae".to_string(),
                    content: invalid,
                },
                FileInputPayload {
                    name: "valid_2.sfae".to_string(),
                    content: valid,
                },
            ],
            Some(4),
        )
        .expect("parse_many_texts should return batch result");

        assert_eq!(batch.files.len(), 2);
        assert_eq!(batch.errors.len(), 1);
        assert_eq!(batch.errors[0].name, "bad.sfae");
        assert_eq!(batch.aggregate_benchmark.iterations, 4);
    }

    #[test]
    fn test_save_text_file_and_parse_path_file_and_directory() {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time valid")
            .as_nanos();
        let scratch_dir = std::env::temp_dir().join(format!("stat_final_fio_test_{}", unique_suffix));
        fs::create_dir_all(&scratch_dir).expect("create temp test dir");

        let file_a = scratch_dir.join("doc_a.sfae");
        let file_b = scratch_dir.join("doc_b.txt");
        let sample = get_sample_document();

        save_text_file(file_a.to_string_lossy().into_owned(), sample.clone())
            .expect("save_text_file for doc_a should succeed");
        save_text_file(file_b.to_string_lossy().into_owned(), sample)
            .expect("save_text_file for doc_b should succeed");

        // Single file parse_path
        let single_res = parse_path(file_a.to_string_lossy().into_owned(), Some(3))
            .expect("parse_path on single file should succeed");
        assert_eq!(single_res.files.len(), 1);
        assert_eq!(single_res.files[0].name, "doc_a.sfae");

        // Directory parse_path
        let dir_res = parse_path(scratch_dir.to_string_lossy().into_owned(), Some(3))
            .expect("parse_path on directory should succeed");
        assert_eq!(dir_res.files.len(), 2);
        assert!(dir_res.errors.is_empty());

        let _ = fs::remove_dir_all(&scratch_dir);
    }
}

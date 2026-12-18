// Implements: PAR-01, PAR-02, PAR-03, BMK-01, BMK-02, BMK-03, BMK-04, BMK-05, FIO-01, FIO-02, FIO-03, FIO-04, FIO-05
#[allow(non_snake_case)]
pub mod AST;
pub mod commands;
pub mod parser;
pub mod stats;

pub use AST::{BodyItem, Link, Ls, Par, Ref, SpaceFaeFile, Title};
pub use commands::{
    BatchParseResult, FileInputPayload, FileParseError, ParsedDocumentResult, get_sample_document,
    parse_many_texts, parse_path, parse_single_text, save_text_file,
};
pub use parser::{
    MAX_INPUT_BYTES, ParseError, parse_optimized, parse_unoptimized, sample_spacefae_document,
};
pub use stats::{
    BenchmarkComparison, ComparativeStats, DEFAULT_ITERATIONS, DescriptiveStats,
    build_benchmark_comparison, compute_comparative_stats, compute_descriptive_stats,
    run_parser_benchmark,
};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            parse_single_text,
            parse_many_texts,
            parse_path,
            save_text_file,
            get_sample_document
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

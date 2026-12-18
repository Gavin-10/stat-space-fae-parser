# 002. AST and Parser Engine

Status: active
Depends on: 001-overview

## Context

The core of `stat-final` is a dual-implementation parser in Rust that transforms the custom SpaceFae domain-specific text format into an Abstract Syntax Tree (`SpaceFaeFile` in `src-tauri/src/AST.rs`) and serializes it to JSON. To demonstrate measurable performance differences for statistical analysis, the engine includes both an unoptimized baseline implementation and an optimized implementation.

## Grammar & AST Specification (`SpaceFaeFile`)

### AST Data Structures (`src-tauri/src/AST.rs`)
- `SpaceFaeFile`:
  - `head_author: String`
  - `other_authors: Vec<String>`
  - `title: String`
  - `body: Vec<BodyItem>`
- `BodyItem`:
  - `SecondaryTitle(Title)`
  - `TertiaryTitle(Title)`
  - `Paragraph(Par)`
  - `List(Ls)`
  - `Reference(Ref)`
- `Title`: `{ text: String, reference_id: Option<String> }`
- `Par`: `{ text: String, link: Option<Link> }`
- `Ls`: `{ ordered: bool, title: Option<String>, items: Vec<String>, link: Option<Link>, reference_id: Option<String> }`
- `Ref`: `{ text: String, reference_id: String }`
- `Link`: `{ title: String, author: String }`

### Grammar Rules
1. **Head Author (Line 1, mandatory)**:
   - The first non-empty line of the file must be `-[Head Author]-`. There is exactly one head author.
2. **Sub-Authors (Optional, immediately following Head Author)**:
   - Written as `-Sub author one, two, three-` (enclosed in single `-`...`-`), split by commas and trimmed into `other_authors: Vec<String>`.
3. **Main Title (Exactly one per file, any position)**:
   - Written as `|The main title of the document|` (single `|` delimiters).
   - A file must have exactly one main title; zero or multiple main titles produce a syntax error.
   - The main title is not referenceable (cannot have a `` `reference id` ``).
4. **Element Boundaries & Whitespace**:
   - Body elements are separated by two or more newlines (`\n\n`).
   - Whitespace around reserved symbols/keywords is insignificant, except for double newlines (`\n\n`) separating body elements.
5. **Secondary & Tertiary Titles**:
   - Secondary title: `||secondary title text||` with optional trailing `` `reference id` ``.
   - Tertiary title: `|||tertiary title text|||` with optional trailing `` `reference id` ``.
6. **Lists**:
   - Header syntax: `{optional list header : ordered}`, `{optional list header : unordered}`, `{ordered}`, or `{unordered}`, optionally followed by `` `reference id` `` on the header line (or trailing the list).
   - Followed by one or more list items starting with `- item text` (one per line). A list with zero items is a syntax error.
   - After the list items (before the double-newline terminator), an optional external citation `[the title of the document : the author]` (`Link`) may appear on a following line. Any other non-item, non-link line following a list item before a double return is a syntax error.
7. **Paragraphs**:
   - Standard text lines within a single body block. Single newlines are not significant (lines join with a single space). Curly braces `{...}` may appear inside paragraph text.
   - Disallowed pattern: a number followed by a decimal point (`1.`, `2.`, `3.`, etc., i.e. digits followed by `.`) is forbidden inside paragraphs and must raise a syntax error.
   - Optional trailing citation line at the bottom of the paragraph block: `[the title of the document : the author]` (`Link`).
8. **Points of Reference**:
   - Written as `-> Some descriptive text `reference id`` (or `-> text: `reference id``).
   - Cross-reference validation: Every `reference_id` targeted by a `->` `Reference` element must exist on a `SecondaryTitle`, `TertiaryTitle`, or `List` in the document, and defined `reference_id`s must be unique. Missing or duplicate reference IDs produce a syntax error.

## Goals

- Define a clear, serializable AST representation in Rust (`src-tauri/src/AST.rs`) for the SpaceFae text format.
- Implement an unoptimized baseline parser using straightforward, naive string allocations and multi-pass collection scanning.
- Implement an optimized parser leveraging zero-copy slices (`&str` / `&[u8]`), single-pass scanning, pre-allocated capacities, and algorithmic improvements.
- Guarantee 100% output equivalence between both parser implementations.

## Non-goals

- Using external parser-combinator or lexer crates (such as `nom`, `pest`, `lalrpop`, or `regex`).
- Supporting binary input formats.

## Requirements

- `PAR-01`: Define the AST data structures in `src-tauri/src/AST.rs` deriving `serde::Serialize`, `serde::Deserialize`, `Clone`, `PartialEq`, and `Debug` so any parsed document serializes deterministically to JSON via `serde_json`.
- `PAR-02`: Implement the unoptimized parser (`parse_unoptimized(input: Vec<u8>)`) using naive owned `String` allocations, multi-pass scanning, and unbuffered allocations as a clear baseline.
- `PAR-03`: Implement the optimized parser (`parse_optimized(input: Vec<u8>)`) using zero-copy borrowing (`&str` / `&[u8]` byte slices over the input buffer), single-pass scanning, pre-allocated vectors, and algorithmic/data-structure optimizations.
- `PAR-04`: Both parsers must return structured, human-readable syntax error messages (including line/column context) when given malformed input text (missing head author on line 1, missing/duplicate main title, main title with reference id, `1.` numbered pattern in paragraph, non-reference line after list, empty list, or unresolved/duplicate `reference id`).
- `PAR-05`: Both parsers must handle input sizes up to 10 MB using only `std` and `serde` / `serde_json`.
- `PAR-06`: Automated Rust unit tests (`cargo test`) must verify that `parse_unoptimized` and `parse_optimized` produce identical ASTs and identical JSON strings across all sample inputs and edge cases.

## Done when

- Both `parse_unoptimized` and `parse_optimized` compile without external crates beyond the existing `Cargo.toml`.
- `cargo test` passes with automated equivalence and error-case tests confirming identical JSON output and error handling for all test fixtures.

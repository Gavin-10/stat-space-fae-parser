use std::collections::HashSet;
use std::fmt;
use serde::{Deserialize, Serialize};

use crate::AST::{BodyItem, Link, Ls, Par, Ref, SpaceFaeFile, Title};

pub const MAX_INPUT_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl ParseError {
    pub fn new(line: usize, column: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            column,
            message: message.into(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Syntax error at line {}, column {}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for ParseError {}


pub fn sample_spacefae_document() -> String {
    [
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
    ]
    .join("\n")
}

// ============================================================================
// UNOPTIMIZED BASELINE PARSER (PAR-02)
// ============================================================================

/// Unoptimized baseline parser (`PAR-02`).
///
/// Intentionally uses naive owned `String::from_utf8` conversion, full-document
/// `.replace()` string copies, multi-pass line cloning into unbuffered `Vec`s,
/// character-by-character `Vec<char>` conversions, repeated string concatenations,
/// and $O(N)$ linear `Vec<String>` scans for reference ID lookup to establish a
/// clear baseline for statistical comparison against `parse_optimized`.
pub fn parse_unoptimized(input: Vec<u8>) -> Result<SpaceFaeFile, ParseError> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(ParseError::new(
            1,
            1,
            format!(
                "Input size ({} bytes) exceeds the 10 MB maximum limit ({} bytes)",
                input.len(),
                MAX_INPUT_BYTES
            ),
        ));
    }

    let raw_input = String::from_utf8(input)
        .map_err(|_| ParseError::new(1, 1, "Input is not valid UTF-8"))?;

    // Pass 1: Normalize CRLF and standalone CR into fresh owned Strings and clone every line into a Vec.
    let normalized: String = raw_input.replace("\r\n", "\n").replace('\r', "\n");
    let mut indexed_lines: Vec<(usize, String)> = Vec::new();
    for (idx, raw_line) in normalized.split('\n').enumerate() {
        indexed_lines.push((idx + 1, raw_line.to_string()));
    }

    // Pass 2: Validate mandatory head author on line 1.
    if indexed_lines.is_empty() {
        return Err(ParseError::new(
            1,
            1,
            "Empty document: first line must be head author '-[Head Author]-'",
        ));
    }

    let (_first_line_num, first_line_raw) = indexed_lines[0].clone();
    let first_trimmed = first_line_raw.trim().to_string();
    if first_trimmed.is_empty() {
        return Err(ParseError::new(
            1,
            1,
            "Empty document: first line must be head author '-[Head Author]-'",
        ));
    }
    if !first_trimmed.starts_with("-[") || !first_trimmed.ends_with("]-") || first_trimmed.len() < 4
    {
        return Err(ParseError::new(
            1,
            1,
            "First line must be a head author in the format '-[Head Author]-'",
        ));
    }

    let head_author = first_trimmed[2..first_trimmed.len() - 2].trim().to_string();
    if head_author.is_empty() {
        return Err(ParseError::new(
            1,
            1,
            "Head author inside '-[...]-' cannot be empty",
        ));
    }
    let mut cursor: usize = 1;

    // Pass 3: Check for optional sub-authors line `-sub1, sub2, sub3-` after head author.
    while cursor < indexed_lines.len() && indexed_lines[cursor].1.trim().is_empty() {
        cursor += 1;
    }

    let mut other_authors: Vec<String> = Vec::new();
    if cursor < indexed_lines.len() {
        let (sub_line_num, sub_raw) = indexed_lines[cursor].clone();
        let sub_trimmed = sub_raw.trim().to_string();
        if is_sub_authors_line(&sub_trimmed) {
            let inner = sub_trimmed[1..sub_trimmed.len() - 1].to_string();
            let pieces: Vec<String> = inner.split(',').map(|s| s.trim().to_string()).collect();
            for piece in pieces {
                if !piece.is_empty() {
                    other_authors.push(piece);
                }
            }
            if other_authors.is_empty() {
                return Err(ParseError::new(
                    sub_line_num,
                    1,
                    "Sub-authors list inside '-...-' cannot be empty",
                ));
            }
            cursor += 1;
        }
    }

    // Pass 4: Group remaining lines into blocks separated by blank lines (cloning Strings).
    let mut blocks: Vec<Vec<(usize, String)>> = Vec::new();
    let mut current_block: Vec<(usize, String)> = Vec::new();

    while cursor < indexed_lines.len() {
        let (line_num, line_str) = indexed_lines[cursor].clone();
        if line_str.trim().is_empty() {
            if !current_block.is_empty() {
                blocks.push(current_block);
                current_block = Vec::new();
            }
        } else {
            current_block.push((line_num, line_str));
        }
        cursor += 1;
    }
    if !current_block.is_empty() {
        blocks.push(current_block);
    }

    // Pass 5: Parse blocks into AST nodes using naive String allocations and linear Vec lookups.
    let mut main_title: Option<String> = None;
    let mut body: Vec<BodyItem> = Vec::new();
    let mut defined_refs: Vec<String> = Vec::new();
    let mut pending_refs: Vec<(usize, String)> = Vec::new();

    for block in blocks {
        let (first_line_num, first_line_raw) = block[0].clone();
        let first_trimmed = first_line_raw.trim().to_string();

        if first_trimmed.starts_with("-[") {
            return Err(ParseError::new(
                first_line_num,
                1,
                "Only one head author '-[...]-' is allowed and must be on line 1",
            ));
        }

        if first_trimmed.starts_with('|') {
            let pipe_count = first_trimmed.chars().take_while(|&c| c == '|').count();
            match pipe_count {
                1 => {
                    if block.len() > 1 {
                        return Err(ParseError::new(
                            block[1].0,
                            1,
                            "Main title must be separated from following elements by a blank line",
                        ));
                    }
                    let parsed_title = parse_main_title_line(first_line_num, &first_trimmed)?;
                    if main_title.is_some() {
                        return Err(ParseError::new(
                            first_line_num,
                            1,
                            "Document can only contain one main title '|...|'",
                        ));
                    }
                    main_title = Some(parsed_title);
                }
                2 => {
                    if block.len() > 1 {
                        return Err(ParseError::new(
                            block[1].0,
                            1,
                            "Secondary title must be separated from following elements by a blank line",
                        ));
                    }
                    let title_node = parse_sub_title_line(first_line_num, &first_trimmed, 2)?;
                    if let Some(ref ref_id) = title_node.reference_id {
                        // Naive O(N) linear scan over Vec<String>
                        if defined_refs.iter().any(|existing| existing == ref_id) {
                            return Err(ParseError::new(
                                first_line_num,
                                1,
                                format!("Duplicate reference ID '`{}`'", ref_id),
                            ));
                        }
                        defined_refs.push(ref_id.clone());
                    }
                    body.push(BodyItem::SecondaryTitle(title_node));
                }
                3 => {
                    if block.len() > 1 {
                        return Err(ParseError::new(
                            block[1].0,
                            1,
                            "Tertiary title must be separated from following elements by a blank line",
                        ));
                    }
                    let title_node = parse_sub_title_line(first_line_num, &first_trimmed, 3)?;
                    if let Some(ref ref_id) = title_node.reference_id {
                        if defined_refs.iter().any(|existing| existing == ref_id) {
                            return Err(ParseError::new(
                                first_line_num,
                                1,
                                format!("Duplicate reference ID '`{}`'", ref_id),
                            ));
                        }
                        defined_refs.push(ref_id.clone());
                    }
                    body.push(BodyItem::TertiaryTitle(title_node));
                }
                _ => {
                    return Err(ParseError::new(
                        first_line_num,
                        1,
                        "Invalid title delimiter: maximum 3 pipes ('|||') allowed",
                    ));
                }
            }
        } else if first_trimmed.starts_with("->") {
            if block.len() > 1 {
                return Err(ParseError::new(
                    block[1].0,
                    1,
                    "Reference element '->' must be separated from following elements by a blank line",
                ));
            }
            let ref_node = parse_reference_line(first_line_num, &first_trimmed)?;
            pending_refs.push((first_line_num, ref_node.reference_id.clone()));
            body.push(BodyItem::Reference(ref_node));
        } else if is_list_block_unopt(&block) {
            let list_node = parse_list_block_unopt(&block)?;
            if let Some(ref ref_id) = list_node.reference_id {
                if defined_refs.iter().any(|existing| existing == ref_id) {
                    return Err(ParseError::new(
                        first_line_num,
                        1,
                        format!("Duplicate reference ID '`{}`'", ref_id),
                    ));
                }
                defined_refs.push(ref_id.clone());
            }
            body.push(BodyItem::List(list_node));
        } else if first_trimmed.starts_with('-') {
            return Err(ParseError::new(
                first_line_num,
                1,
                "Unexpected line starting with '-' outside of a list or header",
            ));
        } else {
            let par_node = parse_paragraph_block_unopt(&block)?;
            body.push(BodyItem::Paragraph(par_node));
        }
    }

    let title = match main_title {
        Some(t) => t,
        None => {
            return Err(ParseError::new(
                1,
                1,
                "Document is missing the mandatory main title '|...|'",
            ));
        }
    };

    // Pass 6: Naive O(R * D) linear search to cross-validate all referenced IDs.
    for (ref_line, target_id) in pending_refs {
        let mut found = false;
        for defined in &defined_refs {
            if defined == &target_id {
                found = true;
                break;
            }
        }
        if !found {
            return Err(ParseError::new(
                ref_line,
                1,
                format!(
                    "Unresolved reference ID '`{}`': no matching title or list defines this ID",
                    target_id
                ),
            ));
        }
    }

    Ok(SpaceFaeFile {
        head_author,
        other_authors,
        title,
        body,
    })
}

fn is_list_block_unopt(block: &[(usize, String)]) -> bool {
    let first_trimmed = block[0].1.trim();
    if !first_trimmed.starts_with('{') {
        return false;
    }
    if block.len() > 1
        && block[1].1.trim().starts_with('-')
        && !block[1].1.trim().starts_with("->")
        && !block[1].1.trim().starts_with("-[")
    {
        return true;
    }
    looks_like_list_header(first_trimmed)
}

fn parse_list_block_unopt(block: &[(usize, String)]) -> Result<Ls, ParseError> {
    let (header_line_num, ref header_raw) = block[0];
    let header_trimmed = header_raw.trim().to_string();
    let (ordered, title, mut reference_id) =
        parse_list_header_line(header_line_num, &header_trimmed)?;

    let mut items: Vec<String> = Vec::new();
    let mut link: Option<Link> = None;
    let mut in_items_phase = true;

    for (line_num, raw_line) in block.iter().skip(1) {
        let trimmed = raw_line.trim().to_string();
        if trimmed.starts_with('-') && !trimmed.starts_with("->") && !trimmed.starts_with("-[") {
            if !in_items_phase {
                return Err(ParseError::new(
                    *line_num,
                    1,
                    "List items cannot appear after a trailing link or reference ID",
                ));
            }
            let item_text = trimmed[1..].trim().to_string();
            if item_text.is_empty() {
                return Err(ParseError::new(
                    *line_num,
                    1,
                    "List item '-' cannot be empty",
                ));
            }
            items.push(item_text);
        } else {
            if items.is_empty() {
                return Err(ParseError::new(
                    *line_num,
                    1,
                    "List must contain at least one '- item' line",
                ));
            }
            in_items_phase = false;
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                if link.is_some() {
                    return Err(ParseError::new(
                        *line_num,
                        1,
                        "List can have at most one external link '[title : author]'",
                    ));
                }
                link = Some(parse_link_token(*line_num, &trimmed)?);
            } else if trimmed.starts_with('`') && trimmed.ends_with('`') && trimmed.len() >= 2 {
                if reference_id.is_some() {
                    return Err(ParseError::new(
                        *line_num,
                        1,
                        "List already has a reference ID",
                    ));
                }
                let id = parse_backtick_ref_token(*line_num, &trimmed)?;
                reference_id = Some(id);
            } else {
                return Err(ParseError::new(
                    *line_num,
                    1,
                    "Invalid line following list items: only '[title : author]' or '`reference id`' is allowed before a blank line",
                ));
            }
        }
    }

    if items.is_empty() {
        return Err(ParseError::new(
            header_line_num,
            1,
            "List must contain at least one '- item' line",
        ));
    }

    Ok(Ls {
        ordered,
        title,
        items,
        link,
        reference_id,
    })
}

fn parse_paragraph_block_unopt(block: &[(usize, String)]) -> Result<Par, ParseError> {
    let (first_line_num, ref first_raw) = block[0];
    let first_trimmed = first_raw.trim();
    if block.len() == 1 && first_trimmed.starts_with('[') && first_trimmed.ends_with(']') {
        return Err(ParseError::new(
            first_line_num,
            1,
            "Standalone link '[title : author]' is not allowed without paragraph text",
        ));
    }

    let (text_lines, link) = if block.len() >= 2 {
        let (last_line_num, ref last_raw) = block[block.len() - 1];
        let last_trimmed = last_raw.trim();
        if last_trimmed.starts_with('[') && last_trimmed.ends_with(']') {
            let parsed_link = parse_link_token(last_line_num, last_trimmed)?;
            (&block[..block.len() - 1], Some(parsed_link))
        } else {
            (block, None)
        }
    } else {
        (block, None)
    };

    let mut combined = String::new();
    for (idx, (line_num, raw_line)) in text_lines.iter().enumerate() {
        let trimmed = raw_line.trim().to_string();
        if idx > 0
            && (trimmed.starts_with('|')
                || trimmed.starts_with("->")
                || trimmed.starts_with("-[")
                || (trimmed.starts_with('-') && !trimmed.starts_with("--")))
        {
            return Err(ParseError::new(
                *line_num,
                1,
                "Missing blank line before element inside paragraph block",
            ));
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            return Err(ParseError::new(
                *line_num,
                1,
                "External citation link '[title : author]' must appear on the last line of the paragraph",
            ));
        }

        // Naive Vec<char> scan for disallowed numbered pattern `<digits>.`
        if let Some(col) = find_numbered_pattern_unopt(raw_line) {
            return Err(ParseError::new(
                *line_num,
                col,
                "Number followed by a decimal point (e.g. '1.') is not allowed inside a paragraph",
            ));
        }

        if combined.is_empty() {
            combined = trimmed;
        } else {
            combined = format!("{} {}", combined, trimmed);
        }
    }

    Ok(Par {
        text: combined,
        link,
    })
}

fn find_numbered_pattern_unopt(line: &str) -> Option<usize> {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i < chars.len() && chars[i] == '.' {
                // Report 1-based byte column matching parse_optimized
                let byte_col = line
                    .char_indices()
                    .nth(start)
                    .map(|(b, _)| b + 1)
                    .unwrap_or(1);
                return Some(byte_col);
            }
        } else {
            i += 1;
        }
    }
    None
}

// ============================================================================
// OPTIMIZED PARSER (PAR-03)
// ============================================================================

/// Optimized parser (`PAR-03`).
///
/// Validates UTF-8 in place with `std::str::from_utf8(&input)` without reallocating,
/// uses zero-copy string slices (`&str`) and byte scanning (`&[u8]`) in a single-pass
/// line iterator without intermediate `.replace()` or `Vec<String>` allocations,
/// pre-allocates vector and string capacities (`Vec::with_capacity`, `String::with_capacity`),
/// and uses a pre-allocated `HashSet<&str>` for $O(1)$ zero-copy reference ID validation.
pub fn parse_optimized(input: Vec<u8>) -> Result<SpaceFaeFile, ParseError> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(ParseError::new(
            1,
            1,
            format!(
                "Input size ({} bytes) exceeds the 10 MB maximum limit ({} bytes)",
                input.len(),
                MAX_INPUT_BYTES
            ),
        ));
    }

    let input_str = std::str::from_utf8(&input)
        .map_err(|_| ParseError::new(1, 1, "Input is not valid UTF-8"))?;

    let len = input_str.len();
    let mut pos: usize = 0;
    let mut line_num: usize = 0;

    // 1. Validate mandatory head author on line 1 (first line of document).
    let Some((_ln, first_raw)) = scan_next_line(input_str, &mut pos, &mut line_num) else {
        return Err(ParseError::new(
            1,
            1,
            "Empty document: first line must be head author '-[Head Author]-'",
        ));
    };
    let first_trimmed = trim_ascii_slice(first_raw);
    if first_trimmed.is_empty() {
        return Err(ParseError::new(
            1,
            1,
            "Empty document: first line must be head author '-[Head Author]-'",
        ));
    }
    if !first_trimmed.starts_with("-[") || !first_trimmed.ends_with("]-") || first_trimmed.len() < 4
    {
        return Err(ParseError::new(
            1,
            1,
            "First line must be a head author in the format '-[Head Author]-'",
        ));
    }
    let head_inner = trim_ascii_slice(&first_trimmed[2..first_trimmed.len() - 2]);
    if head_inner.is_empty() {
        return Err(ParseError::new(
            1,
            1,
            "Head author inside '-[...]-' cannot be empty",
        ));
    }
    let head_author = head_inner.to_owned();

    // 2. Advance to next non-empty line to check for optional sub-authors `-sub1, sub2-`.
    let mut first_pending_line: Option<(usize, &str)> = None;
    let mut other_authors: Vec<String> = Vec::new();

    while let Some((ln, raw_line)) = scan_next_line(input_str, &mut pos, &mut line_num) {
        let trimmed = trim_ascii_slice(raw_line);
        if trimmed.is_empty() {
            continue;
        }
        if is_sub_authors_line(trimmed) {
            let inner = &trimmed[1..trimmed.len() - 1];
            let approx_count = inner.as_bytes().iter().filter(|&&b| b == b',').count() + 1;
            other_authors.reserve(approx_count);
            for part in inner.split(',') {
                let piece = trim_ascii_slice(part);
                if !piece.is_empty() {
                    other_authors.push(piece.to_owned());
                }
            }
            if other_authors.is_empty() {
                return Err(ParseError::new(
                    ln,
                    1,
                    "Sub-authors list inside '-...-' cannot be empty",
                ));
            }
        } else {
            first_pending_line = Some((ln, raw_line));
        }
        break;
    }

    // Pre-allocate capacities based on input byte size (~120 bytes per block average).
    let estimated_blocks = (len / 120).max(8);
    let mut main_title: Option<String> = None;
    let mut body: Vec<BodyItem> = Vec::with_capacity(estimated_blocks);
    let mut defined_refs: HashSet<&str> = HashSet::with_capacity(estimated_blocks / 2 + 4);
    let mut pending_refs: Vec<(usize, &str)> = Vec::with_capacity(estimated_blocks / 4 + 4);
    let mut block_buf: Vec<(usize, &str)> = Vec::with_capacity(16);

    if let Some(pending) = first_pending_line {
        block_buf.push(pending);
    }

    while let Some((ln, raw_line)) = scan_next_line(input_str, &mut pos, &mut line_num) {
        let trimmed = trim_ascii_slice(raw_line);
        if trimmed.is_empty() {
            if !block_buf.is_empty() {
                process_block_optimized(
                    &block_buf,
                    &mut main_title,
                    &mut body,
                    &mut defined_refs,
                    &mut pending_refs,
                )?;
                block_buf.clear();
            }
        } else {
            block_buf.push((ln, raw_line));
        }
    }

    if !block_buf.is_empty() {
        process_block_optimized(
            &block_buf,
            &mut main_title,
            &mut body,
            &mut defined_refs,
            &mut pending_refs,
        )?;
    }

    let title = match main_title {
        Some(t) => t,
        None => {
            return Err(ParseError::new(
                1,
                1,
                "Document is missing the mandatory main title '|...|'",
            ));
        }
    };

    // O(1) HashSet validation for all reference IDs (zero extra String allocations).
    for (ref_line, target_id) in pending_refs {
        if !defined_refs.contains(target_id) {
            return Err(ParseError::new(
                ref_line,
                1,
                format!(
                    "Unresolved reference ID '`{}`': no matching title or list defines this ID",
                    target_id
                ),
            ));
        }
    }

    Ok(SpaceFaeFile {
        head_author,
        other_authors,
        title,
        body,
    })
}

#[inline]
fn scan_next_line<'a>(
    input: &'a str,
    pos: &mut usize,
    line_num: &mut usize,
) -> Option<(usize, &'a str)> {
    let bytes = input.as_bytes();
    let len = bytes.len();
    if *pos >= len {
        return None;
    }
    let start = *pos;
    let mut i = start;
    while i < len && bytes[i] != b'\n' && bytes[i] != b'\r' {
        i += 1;
    }
    let end = i;
    if i < len {
        if bytes[i] == b'\r' && i + 1 < len && bytes[i + 1] == b'\n' {
            *pos = i + 2;
        } else {
            *pos = i + 1;
        }
    } else {
        *pos = len;
    }
    *line_num += 1;
    Some((*line_num, &input[start..end]))
}

#[inline]
fn trim_ascii_slice(s: &str) -> &str {
    s.trim()
}

fn process_block_optimized<'a>(
    block: &[(usize, &'a str)],
    main_title: &mut Option<String>,
    body: &mut Vec<BodyItem>,
    defined_refs: &mut HashSet<&'a str>,
    pending_refs: &mut Vec<(usize, &'a str)>,
) -> Result<(), ParseError> {
    let (first_line_num, first_raw) = block[0];
    let first_trimmed = trim_ascii_slice(first_raw);

    let first_bytes = first_trimmed.as_bytes();
    if first_bytes.starts_with(b"-[") {
        return Err(ParseError::new(
            first_line_num,
            1,
            "Only one head author '-[...]-' is allowed and must be on line 1",
        ));
    }

    if first_bytes.first() == Some(&b'|') {
        let mut pipe_count = 0;
        while pipe_count < first_bytes.len() && first_bytes[pipe_count] == b'|' {
            pipe_count += 1;
        }
        match pipe_count {
            1 => {
                if block.len() > 1 {
                    return Err(ParseError::new(
                        block[1].0,
                        1,
                        "Main title must be separated from following elements by a blank line",
                    ));
                }
                let parsed_title = parse_main_title_line(first_line_num, first_trimmed)?;
                if main_title.is_some() {
                    return Err(ParseError::new(
                        first_line_num,
                        1,
                        "Document can only contain one main title '|...|'",
                    ));
                }
                *main_title = Some(parsed_title);
            }
            2 => {
                if block.len() > 1 {
                    return Err(ParseError::new(
                        block[1].0,
                        1,
                        "Secondary title must be separated from following elements by a blank line",
                    ));
                }
                let (title_node, raw_ref_slice) =
                    parse_sub_title_line_slice(first_line_num, first_trimmed, 2)?;
                if let Some(ref_slice) = raw_ref_slice
                    && !defined_refs.insert(ref_slice)
                {
                    return Err(ParseError::new(
                        first_line_num,
                        1,
                        format!("Duplicate reference ID '`{}`'", ref_slice),
                    ));
                }
                body.push(BodyItem::SecondaryTitle(title_node));
            }
            3 => {
                if block.len() > 1 {
                    return Err(ParseError::new(
                        block[1].0,
                        1,
                        "Tertiary title must be separated from following elements by a blank line",
                    ));
                }
                let (title_node, raw_ref_slice) =
                    parse_sub_title_line_slice(first_line_num, first_trimmed, 3)?;
                if let Some(ref_slice) = raw_ref_slice
                    && !defined_refs.insert(ref_slice)
                {
                    return Err(ParseError::new(
                        first_line_num,
                        1,
                        format!("Duplicate reference ID '`{}`'", ref_slice),
                    ));
                }
                body.push(BodyItem::TertiaryTitle(title_node));
            }
            _ => {
                return Err(ParseError::new(
                    first_line_num,
                    1,
                    "Invalid title delimiter: maximum 3 pipes ('|||') allowed",
                ));
            }
        }
    } else if first_bytes.starts_with(b"->") {
        if block.len() > 1 {
            return Err(ParseError::new(
                block[1].0,
                1,
                "Reference element '->' must be separated from following elements by a blank line",
            ));
        }
        let (ref_node, ref_slice) = parse_reference_line_slice(first_line_num, first_trimmed)?;
        pending_refs.push((first_line_num, ref_slice));
        body.push(BodyItem::Reference(ref_node));
    } else if is_list_block_opt(block) {
        let (list_node, ref_slice) = parse_list_block_opt(block)?;
        if let Some(r_slice) = ref_slice
            && !defined_refs.insert(r_slice)
        {
            return Err(ParseError::new(
                first_line_num,
                1,
                format!("Duplicate reference ID '`{}`'", r_slice),
            ));
        }
        body.push(BodyItem::List(list_node));
    } else if first_bytes.first() == Some(&b'-') {
        return Err(ParseError::new(
            first_line_num,
            1,
            "Unexpected line starting with '-' outside of a list or header",
        ));
    } else {
        let par_node = parse_paragraph_block_opt(block)?;
        body.push(BodyItem::Paragraph(par_node));
    }

    Ok(())
}

#[inline]
fn is_list_block_opt(block: &[(usize, &str)]) -> bool {
    let first_trimmed = trim_ascii_slice(block[0].1);
    if !first_trimmed.starts_with('{') {
        return false;
    }
    if block.len() > 1 {
        let second_trimmed = trim_ascii_slice(block[1].1);
        if second_trimmed.starts_with('-')
            && !second_trimmed.starts_with("->")
            && !second_trimmed.starts_with("-[")
        {
            return true;
        }
    }
    looks_like_list_header(first_trimmed)
}

fn parse_list_block_opt<'a>(
    block: &[(usize, &'a str)],
) -> Result<(Ls, Option<&'a str>), ParseError> {
    let (header_line_num, header_raw) = block[0];
    let header_trimmed = trim_ascii_slice(header_raw);
    let (ordered, title, mut ref_slice) =
        parse_list_header_line_slice(header_line_num, header_trimmed)?;

    let mut items: Vec<String> = Vec::with_capacity(block.len());
    let mut link: Option<Link> = None;
    let mut in_items_phase = true;

    for &(line_num, raw_line) in &block[1..] {
        let trimmed = trim_ascii_slice(raw_line);
        let bytes = trimmed.as_bytes();
        if bytes.first() == Some(&b'-') && !bytes.starts_with(b"->") && !bytes.starts_with(b"-[") {
            if !in_items_phase {
                return Err(ParseError::new(
                    line_num,
                    1,
                    "List items cannot appear after a trailing link or reference ID",
                ));
            }
            let item_text = trim_ascii_slice(&trimmed[1..]);
            if item_text.is_empty() {
                return Err(ParseError::new(
                    line_num,
                    1,
                    "List item '-' cannot be empty",
                ));
            }
            items.push(item_text.to_owned());
        } else {
            if items.is_empty() {
                return Err(ParseError::new(
                    line_num,
                    1,
                    "List must contain at least one '- item' line",
                ));
            }
            in_items_phase = false;
            if bytes.first() == Some(&b'[') && bytes.last() == Some(&b']') {
                if link.is_some() {
                    return Err(ParseError::new(
                        line_num,
                        1,
                        "List can have at most one external link '[title : author]'",
                    ));
                }
                link = Some(parse_link_token(line_num, trimmed)?);
            } else if bytes.first() == Some(&b'`') && bytes.last() == Some(&b'`') && bytes.len() >= 2
            {
                if ref_slice.is_some() {
                    return Err(ParseError::new(
                        line_num,
                        1,
                        "List already has a reference ID",
                    ));
                }
                let id_slice = parse_backtick_ref_slice(line_num, trimmed)?;
                ref_slice = Some(id_slice);
            } else {
                return Err(ParseError::new(
                    line_num,
                    1,
                    "Invalid line following list items: only '[title : author]' or '`reference id`' is allowed before a blank line",
                ));
            }
        }
    }

    if items.is_empty() {
        return Err(ParseError::new(
            header_line_num,
            1,
            "List must contain at least one '- item' line",
        ));
    }

    let reference_id = ref_slice.map(|s| s.to_owned());
    Ok((
        Ls {
            ordered,
            title,
            items,
            link,
            reference_id,
        },
        ref_slice,
    ))
}

fn parse_paragraph_block_opt(block: &[(usize, &str)]) -> Result<Par, ParseError> {
    let (first_line_num, first_raw) = block[0];
    let first_trimmed = trim_ascii_slice(first_raw);
    if block.len() == 1 && first_trimmed.starts_with('[') && first_trimmed.ends_with(']') {
        return Err(ParseError::new(
            first_line_num,
            1,
            "Standalone link '[title : author]' is not allowed without paragraph text",
        ));
    }

    let (text_lines, link) = if block.len() >= 2 {
        let (last_line_num, last_raw) = block[block.len() - 1];
        let last_trimmed = trim_ascii_slice(last_raw);
        let bytes = last_trimmed.as_bytes();
        if bytes.first() == Some(&b'[') && bytes.last() == Some(&b']') {
            let parsed_link = parse_link_token(last_line_num, last_trimmed)?;
            (&block[..block.len() - 1], Some(parsed_link))
        } else {
            (block, None)
        }
    } else {
        (block, None)
    };

    // Pre-calculate exact capacity to construct `Par.text` in a single allocation.
    let mut total_bytes = 0usize;
    for &(_, raw_line) in text_lines {
        total_bytes += trim_ascii_slice(raw_line).len() + 1;
    }
    let mut combined = String::with_capacity(total_bytes);

    for (idx, &(line_num, raw_line)) in text_lines.iter().enumerate() {
        let trimmed = trim_ascii_slice(raw_line);
        let bytes = trimmed.as_bytes();
        if idx > 0
            && (bytes.first() == Some(&b'|')
                || bytes.starts_with(b"->")
                || bytes.starts_with(b"-[")
                || (bytes.first() == Some(&b'-') && !bytes.starts_with(b"--")))
        {
            return Err(ParseError::new(
                line_num,
                1,
                "Missing blank line before element inside paragraph block",
            ));
        }
        if bytes.first() == Some(&b'[') && bytes.last() == Some(&b']') {
            return Err(ParseError::new(
                line_num,
                1,
                "External citation link '[title : author]' must appear on the last line of the paragraph",
            ));
        }

        // Single-pass byte-slice scan for `<digits>.`
        if let Some(col) = find_numbered_pattern_opt(raw_line.as_bytes()) {
            return Err(ParseError::new(
                line_num,
                col,
                "Number followed by a decimal point (e.g. '1.') is not allowed inside a paragraph",
            ));
        }

        if !combined.is_empty() {
            combined.push(' ');
        }
        combined.push_str(trimmed);
    }

    Ok(Par {
        text: combined,
        link,
    })
}

#[inline]
fn find_numbered_pattern_opt(bytes: &[u8]) -> Option<usize> {
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i < len && bytes[i] == b'.' {
                return Some(start + 1);
            }
        } else {
            i += 1;
        }
    }
    None
}

// ============================================================================
// SHARED GRAMMAR TOKEN HELPERS
// ============================================================================

#[inline]
fn is_sub_authors_line(trimmed: &str) -> bool {
    let bytes = trimmed.as_bytes();
    bytes.len() >= 2
        && bytes[0] == b'-'
        && bytes[bytes.len() - 1] == b'-'
        && !bytes.starts_with(b"-[")
        && !bytes.starts_with(b"->")
}

#[inline]
fn looks_like_list_header(trimmed: &str) -> bool {
    if !trimmed.starts_with('{') {
        return false;
    }
    let Some(close_idx) = trimmed.find('}') else {
        return false;
    };
    let inner = trimmed[1..close_idx].trim();
    let after = trimmed[close_idx + 1..].trim();
    if !after.is_empty() && !(after.starts_with('`') && after.ends_with('`')) {
        return false;
    }
    if inner == "ordered" || inner == "unordered" {
        return true;
    }
    if let Some((_title_part, mode_part)) = inner.rsplit_once(':') {
        let mode = mode_part.trim();
        if mode == "ordered" || mode == "unordered" {
            return true;
        }
    }
    !after.is_empty()
}

fn parse_main_title_line(line_num: usize, trimmed: &str) -> Result<String, ParseError> {
    let rest = &trimmed[1..];
    let Some(close_idx) = rest.find('|') else {
        return Err(ParseError::new(
            line_num,
            1,
            "Unclosed main title '|...|'",
        ));
    };
    let title_text = rest[..close_idx].trim();
    let after = rest[close_idx + 1..].trim();
    if !after.is_empty() {
        if after.starts_with('`') {
            return Err(ParseError::new(
                line_num,
                1,
                "Main title '|...|' cannot have a reference ID",
            ));
        }
        return Err(ParseError::new(
            line_num,
            1,
            "Unexpected trailing content after main title '|...|'",
        ));
    }
    if title_text.is_empty() {
        return Err(ParseError::new(
            line_num,
            1,
            "Main title '|...|' cannot be empty",
        ));
    }
    Ok(title_text.to_owned())
}

fn parse_sub_title_line(
    line_num: usize,
    trimmed: &str,
    pipes: usize,
) -> Result<Title, ParseError> {
    let (title, _) = parse_sub_title_line_slice(line_num, trimmed, pipes)?;
    Ok(title)
}

fn parse_sub_title_line_slice(
    line_num: usize,
    trimmed: &str,
    pipes: usize,
) -> Result<(Title, Option<&str>), ParseError> {
    let delim = if pipes == 2 { "||" } else { "|||" };
    let kind_label = if pipes == 2 {
        "Secondary title '||...||'"
    } else {
        "Tertiary title '|||...|||'"
    };

    let rest = &trimmed[pipes..];
    let Some(close_idx) = rest.find(delim) else {
        return Err(ParseError::new(
            line_num,
            1,
            format!("Unclosed {}", kind_label),
        ));
    };

    let after_delim = &rest[close_idx + pipes..];
    if after_delim.starts_with('|') {
        return Err(ParseError::new(
            line_num,
            1,
            format!("Mismatched closing pipes on {}", kind_label),
        ));
    }

    let text = rest[..close_idx].trim();
    if text.is_empty() {
        return Err(ParseError::new(
            line_num,
            1,
            format!("{} cannot be empty", kind_label),
        ));
    }

    let trailing = after_delim.trim();
    let ref_slice = if trailing.is_empty() {
        None
    } else {
        Some(parse_backtick_ref_slice(line_num, trailing)?)
    };

    Ok((
        Title {
            text: text.to_owned(),
            reference_id: ref_slice.map(|s| s.to_owned()),
        },
        ref_slice,
    ))
}

fn parse_reference_line(line_num: usize, trimmed: &str) -> Result<Ref, ParseError> {
    let (node, _) = parse_reference_line_slice(line_num, trimmed)?;
    Ok(node)
}

fn parse_reference_line_slice(
    line_num: usize,
    trimmed: &str,
) -> Result<(Ref, &str), ParseError> {
    let rest = trimmed[2..].trim();
    if !rest.ends_with('`') || rest.len() < 3 {
        return Err(ParseError::new(
            line_num,
            1,
            "Point of reference '->' must end with a backticked `reference id`",
        ));
    }
    let without_closing = &rest[..rest.len() - 1];
    let Some(open_tick_idx) = without_closing.rfind('`') else {
        return Err(ParseError::new(
            line_num,
            1,
            "Point of reference '->' is missing opening backtick for `reference id`",
        ));
    };
    let text = without_closing[..open_tick_idx].trim();
    let ref_slice = without_closing[open_tick_idx + 1..].trim();

    if text.is_empty() {
        return Err(ParseError::new(
            line_num,
            1,
            "Point of reference '->' must include descriptive text before `reference id`",
        ));
    }
    if ref_slice.is_empty() || text.contains('`') {
        return Err(ParseError::new(
            line_num,
            1,
            "Point of reference '->' has an empty or malformed `reference id`",
        ));
    }

    Ok((
        Ref {
            text: text.to_owned(),
            reference_id: ref_slice.to_owned(),
        },
        ref_slice,
    ))
}

fn parse_list_header_line(
    line_num: usize,
    trimmed: &str,
) -> Result<(bool, Option<String>, Option<String>), ParseError> {
    let (ordered, title, ref_slice) = parse_list_header_line_slice(line_num, trimmed)?;
    Ok((ordered, title, ref_slice.map(|s| s.to_owned())))
}

fn parse_list_header_line_slice(
    line_num: usize,
    trimmed: &str,
) -> Result<(bool, Option<String>, Option<&str>), ParseError> {
    let Some(close_idx) = trimmed.find('}') else {
        return Err(ParseError::new(
            line_num,
            1,
            "Unclosed list header '{...}'",
        ));
    };
    let inner = trimmed[1..close_idx].trim();
    let after = trimmed[close_idx + 1..].trim();

    let (ordered, title) = if let Some((title_part, mode_part)) = inner.rsplit_once(':') {
        let mode = mode_part.trim();
        let ordered = match mode {
            "ordered" => true,
            "unordered" => false,
            _ => {
                return Err(ParseError::new(
                    line_num,
                    1,
                    "List header mode after ':' must be 'ordered' or 'unordered'",
                ));
            }
        };
        let t = title_part.trim();
        let title = if t.is_empty() {
            None
        } else {
            Some(t.to_owned())
        };
        (ordered, title)
    } else {
        let ordered = match inner {
            "ordered" => true,
            "unordered" => false,
            _ => {
                return Err(ParseError::new(
                    line_num,
                    1,
                    "List header must specify 'ordered' or 'unordered'",
                ));
            }
        };
        (ordered, None)
    };

    let ref_slice = if after.is_empty() {
        None
    } else {
        Some(parse_backtick_ref_slice(line_num, after)?)
    };

    Ok((ordered, title, ref_slice))
}

fn parse_backtick_ref_token(line_num: usize, token: &str) -> Result<String, ParseError> {
    parse_backtick_ref_slice(line_num, token).map(|s| s.to_owned())
}

fn parse_backtick_ref_slice(line_num: usize, token: &str) -> Result<&str, ParseError> {
    let trimmed = token.trim();
    if !trimmed.starts_with('`') || !trimmed.ends_with('`') || trimmed.len() < 2 {
        return Err(ParseError::new(
            line_num,
            1,
            "Reference ID must be enclosed in backticks '`reference id`'",
        ));
    }
    let inner = trimmed[1..trimmed.len() - 1].trim();
    if inner.is_empty() || inner.contains('`') {
        return Err(ParseError::new(
            line_num,
            1,
            "Reference ID inside backticks '`...`' cannot be empty or contain backticks",
        ));
    }
    Ok(inner)
}

fn parse_link_token(line_num: usize, token: &str) -> Result<Link, ParseError> {
    let trimmed = token.trim();
    if !trimmed.starts_with('[') || !trimmed.ends_with(']') || trimmed.len() < 3 {
        return Err(ParseError::new(
            line_num,
            1,
            "External link must be enclosed in brackets '[title : author]'",
        ));
    }
    let inner = trimmed[1..trimmed.len() - 1].trim();
    let Some((title_part, author_part)) = inner.split_once(':') else {
        return Err(ParseError::new(
            line_num,
            1,
            "External link '[title : author]' must contain ':' separating title and author",
        ));
    };
    let title = title_part.trim();
    let author = author_part.trim();
    if title.is_empty() || author.is_empty() {
        return Err(ParseError::new(
            line_num,
            1,
            "External link '[title : author]' must have a non-empty title and author",
        ));
    }
    Ok(Link {
        title: title.to_owned(),
        author: author.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies `PAR-06` and `OVR-04`: `parse_unoptimized` and `parse_optimized` produce
    /// 100% identical `Result<SpaceFaeFile, ParseError>` and serialized JSON strings.
    fn assert_parsers_equivalent(input: &str) -> Result<SpaceFaeFile, ParseError> {
        assert_parsers_equivalent_bytes(input.as_bytes().to_vec())
    }

    fn assert_parsers_equivalent_bytes(input: Vec<u8>) -> Result<SpaceFaeFile, ParseError> {
        let res_unopt = parse_unoptimized(input.clone());
        let res_opt = parse_optimized(input);
        assert_eq!(res_unopt, res_opt, "Parser AST/Error mismatch");
        if let (Ok(ast_u), Ok(ast_o)) = (&res_unopt, &res_opt) {
            let json_u = serde_json::to_string_pretty(ast_u).unwrap();
            let json_o = serde_json::to_string_pretty(ast_o).unwrap();
            assert_eq!(json_u, json_o, "Serialized JSON mismatch");
        }
        res_opt
    }

    // Verifies: PAR-01, PAR-02, PAR-03, PAR-06, OVR-04
    #[test]
    fn test_valid_canonical_document_equivalence() {
        let doc = sample_spacefae_document();
        let ast = assert_parsers_equivalent(&doc).expect("Sample document should parse cleanly");

        assert_eq!(ast.head_author, "Some Head Author");
        assert_eq!(
            ast.other_authors,
            vec![
                "Sub author one".to_string(),
                "two".to_string(),
                "three".to_string()
            ]
        );
        assert_eq!(ast.title, "The main title of the document");
        assert_eq!(ast.body.len(), 5);

        assert_eq!(
            ast.body[0],
            BodyItem::SecondaryTitle(Title {
                text: "Secondary title".to_string(),
                reference_id: Some("reference id".to_string()),
            })
        );
        assert_eq!(
            ast.body[1],
            BodyItem::TertiaryTitle(Title {
                text: "Tertiary title".to_string(),
                reference_id: None,
            })
        );
        assert_eq!(
            ast.body[2],
            BodyItem::Paragraph(Par {
                text: "Standard paragraphs and sentences are just typed. One new line is not significant {also because returns are significant, curly braces inside paragraphs should be fine}".to_string(),
                link: Some(Link {
                    title: "the title of the document".to_string(),
                    author: "the author".to_string(),
                }),
            })
        );
        assert_eq!(
            ast.body[3],
            BodyItem::List(Ls {
                ordered: true,
                title: Some("optional list header".to_string()),
                items: vec!["some item".to_string(), "another item".to_string()],
                link: Some(Link {
                    title: "list source document".to_string(),
                    author: "list author".to_string(),
                }),
                reference_id: Some("reference id 2".to_string()),
            })
        );
        assert_eq!(
            ast.body[4],
            BodyItem::Reference(Ref {
                text: "The last type of element is a point of reference:".to_string(),
                reference_id: "reference id".to_string(),
            })
        );
    }

    // Verifies: PAR-04, PAR-06 (User's exact grammar example with and without intentional error lines)
    #[test]
    fn test_user_grammar_specification_example() {
        let with_intentional_list_error = [
            "-[Head Author]-",
            "-Sub author one, two, three-",
            "",
            "|The main title of the document|",
            "",
            "||secondary title||",
            "",
            "||Some header|| `reference id`",
            "",
            "|||tertiary title|||",
            "",
            "Standard paragraphs and sentences are just typed.",
            "One new line is not significant",
            "followed by ordered or unordered {also because returns are significant, curly braces should be able to be used in paragraphs}",
            "[the title of the document : the author]",
            "",
            "{optional list header : ordered}",
            "- item one",
            "- item two",
            "[the title of the document : the author]",
            "A line following the list, that isnt a reference, should throw a syntax error (this line)",
            "",
            "-> The last type of element is a point of reference: `reference id`",
        ]
        .join("\n");

        let err = assert_parsers_equivalent(&with_intentional_list_error)
            .expect_err("Intentional syntax error line after list must fail");
        assert_eq!(err.line, 21);

        // Removing the intentional syntax error line allows the exact example to succeed
        let valid_version = [
            "-[Head Author]-",
            "-Sub author one, two, three-",
            "",
            "|The main title of the document|",
            "",
            "||secondary title||",
            "",
            "||Some header|| `reference id`",
            "",
            "|||tertiary title|||",
            "",
            "Standard paragraphs and sentences are just typed.",
            "One new line is not significant",
            "followed by ordered or unordered {also because returns are significant, curly braces should be able to be used in paragraphs}",
            "[the title of the document : the author]",
            "",
            "{optional list header : ordered}",
            "- item one",
            "- item two",
            "[the title of the document : the author]",
            "",
            "-> The last type of element is a point of reference: `reference id`",
        ]
        .join("\n");

        let ast = assert_parsers_equivalent(&valid_version)
            .expect("Grammar example with intentional error removed must succeed");
        assert_eq!(ast.head_author, "Head Author");
        assert_eq!(ast.other_authors, vec!["Sub author one", "two", "three"]);
        assert_eq!(ast.title, "The main title of the document");
        assert_eq!(ast.body.len(), 6);
    }

    // Verifies: PAR-04 (Disallowed 1. 2. 3. pattern inside paragraphs)
    #[test]
    fn test_numbered_pattern_in_paragraph_returns_error() {
        let doc = [
            "-[Some Head Author]-",
            "-Sub author one, two, three-",
            "",
            "|The main title of the document|",
            "",
            "Standard paragraphs and sentences are just typed.",
            "One new line is not significant",
            "1. 2. 3. shouldn't be allowed in a paragraph",
            "{also because returns are significant, curly braces inside paragraphs should be fine}",
            "[the title of the document : the author]",
        ]
        .join("\n");

        let err = assert_parsers_equivalent(&doc).expect_err("Should reject 1. 2. 3. in paragraph");
        assert_eq!(err.line, 8);
        assert_eq!(err.column, 1);

        // Mid-line numbered pattern reports exact 1-based column
        let doc_mid = "-[Head Author]-\n\n|Main Title|\n\nThis paragraph has 2. inside it.";
        let err_mid = assert_parsers_equivalent(doc_mid).unwrap_err();
        assert_eq!(err_mid.line, 5);
        assert_eq!(err_mid.column, 20);
    }

    // Verifies: PAR-04 (Line after list that isn't a [doc : author] link or `ref`)
    #[test]
    fn test_non_reference_line_following_list_returns_error() {
        let doc = [
            "-[Some Head Author]-",
            "",
            "|The main title of the document|",
            "",
            "{optional list header : ordered} `reference id 2`",
            "- some item",
            "- another item",
            "A line following the list, that isnt a reference, should throw a syntax error (this line)",
            "",
            "-> The last type of element is a point of reference: `reference id 2`",
        ]
        .join("\n");

        let err = assert_parsers_equivalent(&doc)
            .expect_err("Should reject non-reference line after list");
        assert_eq!(err.line, 8);
    }

    // Verifies: PAR-04 (List with 0 items)
    #[test]
    fn test_empty_list_with_zero_items_returns_error() {
        let doc = [
            "-[Head Author]-",
            "",
            "|Main Title|",
            "",
            "{optional list header : ordered}",
        ]
        .join("\n");

        let err = assert_parsers_equivalent(&doc).expect_err("List with 0 items should fail");
        assert_eq!(err.line, 5);
    }

    // Verifies: PAR-04 (Missing head author on line 1)
    #[test]
    fn test_missing_head_author_on_line_1_returns_error() {
        let doc = "|The main title of the document|\n\nSome paragraph";
        let err = assert_parsers_equivalent(doc).expect_err("Missing head author should fail");
        assert_eq!(err.line, 1);
        assert_eq!(err.column, 1);

        // Leading blank line before head author on line 2 must also fail because head author must be on line 1
        let leading_blank = "\n-[Head Author]-\n\n|Main Title|";
        let err_blank =
            assert_parsers_equivalent(leading_blank).expect_err("Line 1 cannot be blank");
        assert_eq!(err_blank.line, 1);
        assert_eq!(err_blank.column, 1);

        // Empty head author `-[ ]-` must fail
        let empty_author = "-[   ]-\n\n|Main Title|";
        let err_empty = assert_parsers_equivalent(empty_author).unwrap_err();
        assert_eq!(err_empty.line, 1);
    }

    // Verifies: PAR-04 (Main title rules: missing, duplicate, or with reference ID)
    #[test]
    fn test_main_title_rules_missing_duplicate_and_referenceable() {
        // Missing main title
        let no_title = "-[Head Author]-\n\nJust a paragraph.";
        assert!(assert_parsers_equivalent(no_title).is_err());

        // Duplicate main title
        let two_titles = "-[Head Author]-\n\n|Title One|\n\n|Title Two|";
        let err = assert_parsers_equivalent(two_titles).unwrap_err();
        assert_eq!(err.line, 5);

        // Main title with reference id (disallowed)
        let ref_main_title = "-[Head Author]-\n\n|Title One| `main_ref`";
        let err_ref = assert_parsers_equivalent(ref_main_title).unwrap_err();
        assert_eq!(err_ref.line, 3);

        // Main title at the end of the document (valid: main title may appear anywhere among blocks)
        let title_at_end = "-[Head Author]-\n\n||Secondary||\n\nA paragraph.\n\n|Main Title At End|";
        let ast = assert_parsers_equivalent(title_at_end)
            .expect("Main title at end of blocks should succeed");
        assert_eq!(ast.title, "Main Title At End");
        assert_eq!(ast.body.len(), 2);
    }

    // Verifies: PAR-04 (Unresolved and duplicate reference IDs)
    #[test]
    fn test_unresolved_and_duplicate_reference_ids() {
        // Unresolved reference id
        let unresolved = [
            "-[Head Author]-",
            "",
            "|Main Title|",
            "",
            "-> Pointing to non-existent id: `missing_id`",
        ]
        .join("\n");
        let err = assert_parsers_equivalent(&unresolved).unwrap_err();
        assert_eq!(err.line, 5);

        // Duplicate reference id across secondary title and list
        let duplicate = [
            "-[Head Author]-",
            "",
            "|Main Title|",
            "",
            "||Sec Title|| `dup_id`",
            "",
            "{unordered} `dup_id`",
            "- item one",
        ]
        .join("\n");
        let err_dup = assert_parsers_equivalent(&duplicate).unwrap_err();
        assert_eq!(err_dup.line, 7);

        // Forward reference (Reference appears before the SecondaryTitle that defines it)
        let forward_ref = [
            "-[Head Author]-",
            "",
            "|Main Title|",
            "",
            "-> Forward reference to later section: `later_sec`",
            "",
            "||Later Section|| `later_sec`",
        ]
        .join("\n");
        let ast = assert_parsers_equivalent(&forward_ref)
            .expect("Forward reference within document should be valid");
        assert_eq!(ast.body.len(), 2);
    }

    // Verifies: PAR-05, OVR-03, PAR-04 (UTF-8 validation, CRLF/CR normalization, and 10 MB ceiling)
    #[test]
    fn test_utf8_crlf_and_size_limit_validation() {
        // Invalid UTF-8 bytes
        let invalid_utf8 = vec![0xFF, 0xFE, 0xFD];
        let err_utf8 = assert_parsers_equivalent_bytes(invalid_utf8)
            .expect_err("Invalid UTF-8 bytes must return ParseError");
        assert_eq!(err_utf8.line, 1);

        // Input > 10 MB must be rejected identically
        let over_limit = vec![b'a'; MAX_INPUT_BYTES + 1];
        let err_size = assert_parsers_equivalent_bytes(over_limit)
            .expect_err("Input > 10 MB must return ParseError");
        assert_eq!(err_size.line, 1);

        // CRLF (\r\n) and CR (\r) normalization produce the exact same AST as LF (\n)
        let lf_doc = sample_spacefae_document();
        let crlf_doc = lf_doc.replace('\n', "\r\n");
        let cr_doc = lf_doc.replace('\n', "\r");

        let ast_lf = assert_parsers_equivalent(&lf_doc).unwrap();
        let ast_crlf = assert_parsers_equivalent(&crlf_doc).unwrap();
        let ast_cr = assert_parsers_equivalent(&cr_doc).unwrap();
        assert_eq!(ast_lf, ast_crlf);
        assert_eq!(ast_lf, ast_cr);
    }

    // Verifies: PAR-05, PAR-06, OVR-04 (Equivalence across small, medium, and large multi-megabyte inputs)
    #[test]
    fn test_small_medium_and_large_document_equivalence() {
        for &sections in &[5usize, 100, 1500] {
            let mut doc = String::with_capacity(sections * 450 + 128);
            doc.push_str("-[Some Head Author]-\n-Sub author one, two, three-\n\n|The main title of the document|\n\n");
            for i in 1..=sections {
                doc.push_str(&format!("||Secondary Title {i}|| `sec_{i}`\n\n"));
                doc.push_str(&format!("|||Tertiary Title {i}||| `tert_{i}`\n\n"));
                doc.push_str(&format!(
                    "Standard paragraphs and sentences are just typed for section ({i}).\nOne new line is not significant and {{curly braces : inside paragraphs}} are allowed.\n[the title of the document {i} : the author {i}]\n\n"
                ));
                if i % 2 == 1 {
                    doc.push_str(&format!(
                        "{{optional list header {i} : ordered}} `list_{i}`\n- some item {i}\n- another item\n- third item\n[list reference doc {i} : list author {i}]\n\n"
                    ));
                } else {
                    doc.push_str(&format!(
                        "{{unordered}}\n- unordered first item\n- unordered second item\n`list_{i}`\n\n"
                    ));
                }
                doc.push_str(&format!(
                    "-> Point of reference to secondary title: `sec_{i}`\n\n"
                ));
                doc.push_str(&format!("-> Point of reference to list: `list_{i}`\n\n"));
            }

            let ast = assert_parsers_equivalent(&doc)
                .expect("Generated multi-section document must parse without errors");
            assert_eq!(ast.body.len(), sections * 6);
        }
    }
}

//! Deterministic, zero-dependency Production SLOC calculation.
//!
//! Strips blank lines, line/block comments, Python docstrings, and Rust
//! `#[cfg(test)]` blocks while preserving line offsets where needed.

/// Strips Rust `#[cfg(test)]` (and `#[cfg(all(test, ...))]`) blocks while preserving line count.
pub fn strip_rust_cfg_test(content: &str) -> String {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        // Preserve comments and strings outside #[cfg(test)] so attributes inside comments/strings aren't matched
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            out.push_str(&content[start..i]);
            continue;
        }
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let start = i;
            i = skip_rust_block_comment(bytes, i);
            out.push_str(&content[start..i]);
            continue;
        }
        if let Some(end) = try_skip_rust_raw_string(bytes, i) {
            out.push_str(&content[i..end]);
            i = end;
            continue;
        }
        if bytes[i] == b'"' {
            let start = i;
            i = skip_quoted_string(bytes, i, b'"');
            out.push_str(&content[start..i]);
            continue;
        }

        if bytes[i] == b'#' {
            if let Some((attr_end, attr_text)) = read_rust_attribute(content, i) {
                if is_cfg_test_attr(&attr_text) {
                    let block_end = skip_rust_attributed_item(content, attr_end);
                    for &b in &bytes[i..block_end] {
                        if b == b'\n' {
                            out.push('\n');
                        }
                    }
                    i = block_end;
                    continue;
                }
            }
        }

        let ch = content[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

/// Strips comments (and Python standalone docstrings) while preserving line boundaries.
pub fn strip_comments_preserving_lines(ext: &str, content: &str) -> String {
    match ext.to_ascii_lowercase().as_str() {
        "py" => strip_python_comments_and_docstrings(content),
        "rs" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "go" | "java" => {
            strip_c_like_comments(ext.eq_ignore_ascii_case("rs"), content)
        }
        _ => content.to_string(),
    }
}

/// Counts effective production SLOC (excluding blanks, comments, docstrings, and Rust `#[cfg(test)]`).
pub fn count_production_sloc(rel_path: &str, content: &str) -> usize {
    let ext = rel_path
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let without_tests = if ext == "rs" {
        strip_rust_cfg_test(content)
    } else {
        content.to_string()
    };
    let cleaned = strip_comments_preserving_lines(&ext, &without_tests);
    cleaned
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count()
}

fn skip_rust_block_comment(bytes: &[u8], start: usize) -> usize {
    let len = bytes.len();
    let mut i = start + 2;
    let mut depth = 1usize;
    while i < len && depth > 0 {
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
            depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    i
}

fn skip_c_block_comment(bytes: &[u8], start: usize, nested: bool) -> usize {
    if nested {
        return skip_rust_block_comment(bytes, start);
    }
    let len = bytes.len();
    let mut i = start + 2;
    while i < len {
        if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
            return i + 2;
        }
        i += 1;
    }
    len
}

fn skip_quoted_string(bytes: &[u8], start: usize, quote: u8) -> usize {
    let len = bytes.len();
    let mut i = start + 1;
    while i < len {
        if bytes[i] == b'\\' {
            i = (i + 2).min(len);
        } else if bytes[i] == quote {
            return i + 1;
        } else {
            i += 1;
        }
    }
    len
}

fn try_skip_rust_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes[start] != b'r' {
        return None;
    }
    if start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
        return None;
    }
    let len = bytes.len();
    let mut i = start + 1;
    let mut hashes = 0usize;
    while i < len && bytes[i] == b'#' {
        hashes += 1;
        i += 1;
    }
    if i >= len || bytes[i] != b'"' {
        return None;
    }
    i += 1;
    while i < len {
        if bytes[i] == b'"' {
            let mut matched = 0usize;
            while matched < hashes && i + 1 + matched < len && bytes[i + 1 + matched] == b'#' {
                matched += 1;
            }
            if matched == hashes {
                return Some(i + 1 + hashes);
            }
        }
        i += 1;
    }
    Some(len)
}

fn read_rust_attribute(content: &str, hash_idx: usize) -> Option<(usize, String)> {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut i = hash_idx + 1;
    while i < len && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i >= len || bytes[i] != b'[' {
        return None;
    }
    let mut depth = 0usize;
    while i < len {
        if bytes[i] == b'"' {
            i = skip_quoted_string(bytes, i, b'"');
            continue;
        }
        if bytes[i] == b'[' {
            depth += 1;
        } else if bytes[i] == b']' {
            depth -= 1;
            if depth == 0 {
                return Some((i + 1, content[hash_idx..=i].to_string()));
            }
        }
        i += 1;
    }
    None
}

fn is_cfg_test_attr(attr_text: &str) -> bool {
    let compact: String = attr_text.chars().filter(|c| !c.is_whitespace()).collect();
    compact == "#[cfg(test)]"
        || compact.starts_with("#[cfg(all(test,")
        || compact.contains(",test)")
        || compact.contains("(test,") && compact.starts_with("#[cfg(")
}

fn skip_rust_attributed_item(content: &str, mut i: usize) -> usize {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut brace_depth = 0usize;
    let mut entered_brace = false;

    while i < len {
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            i = skip_rust_block_comment(bytes, i);
            continue;
        }
        if let Some(end) = try_skip_rust_raw_string(bytes, i) {
            i = end;
            continue;
        }
        if bytes[i] == b'"' {
            i = skip_quoted_string(bytes, i, b'"');
            continue;
        }
        if !entered_brace && bytes[i] == b';' {
            return i + 1;
        }
        if bytes[i] == b'{' {
            brace_depth += 1;
            entered_brace = true;
        } else if bytes[i] == b'}' && entered_brace {
            brace_depth -= 1;
            if brace_depth == 0 {
                return i + 1;
            }
        }
        i += 1;
    }
    len
}

fn strip_c_like_comments(is_rust: bool, content: &str) -> String {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        if is_rust {
            if let Some(end) = try_skip_rust_raw_string(bytes, i) {
                out.push_str(&content[i..end]);
                i = end;
                continue;
            }
        }
        if bytes[i] == b'"' {
            let start = i;
            i = skip_quoted_string(bytes, i, b'"');
            out.push_str(&content[start..i]);
            continue;
        }
        if !is_rust && (bytes[i] == b'\'' || bytes[i] == b'`') {
            let start = i;
            i = skip_quoted_string(bytes, i, bytes[i]);
            out.push_str(&content[start..i]);
            continue;
        }
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let end = skip_c_block_comment(bytes, i, is_rust);
            for &b in &bytes[i..end] {
                if b == b'\n' {
                    out.push('\n');
                }
            }
            i = end;
            continue;
        }

        let ch = content[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn strip_python_comments_and_docstrings(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut in_docstring: Option<&'static str> = None;

    for raw_line in content.split_inclusive('\n') {
        let (line, nl) = if let Some(stripped) = raw_line.strip_suffix('\n') {
            (stripped, "\n")
        } else {
            (raw_line, "")
        };

        if let Some(delim) = in_docstring {
            if let Some(pos) = line.find(delim) {
                in_docstring = None;
                let rest = &line[pos + 3..];
                out.push_str(strip_python_inline_comment(rest).trim_start());
            }
            out.push_str(nl);
            continue;
        }

        let trimmed = line.trim_start();
        if let Some(delim) = ["\"\"\"", "'''"]
            .into_iter()
            .find(|d| trimmed.starts_with(d))
        {
            let after_open = &trimmed[3..];
            if let Some(close_pos) = after_open.find(delim) {
                let tail = &after_open[close_pos + 3..];
                let cleaned_tail = strip_python_inline_comment(tail);
                if !cleaned_tail.trim().is_empty() {
                    out.push_str(cleaned_tail);
                }
            } else {
                in_docstring = Some(delim);
            }
            out.push_str(nl);
            continue;
        }

        out.push_str(strip_python_inline_comment(line));
        out.push_str(nl);
    }

    out
}

fn strip_python_inline_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut quote: Option<u8> = None;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
        } else if b == b'\'' || b == b'"' {
            quote = Some(b);
        } else if b == b'#' {
            return &line[..i];
        }
        i += 1;
    }
    line
}

//! Structured command tokenization and security evaluation for gauntlet-policy-engine.

#[derive(Debug, PartialEq, Eq)]
pub enum TokenizerError {
    UnclosedQuote,
}

pub fn tokenize_command_line(cmd: &str) -> Result<Vec<Vec<String>>, TokenizerError> {
    let mut segments: Vec<Vec<String>> = Vec::new();
    let mut current_segment: Vec<String> = Vec::new();
    let mut current_token = String::new();

    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut escaped = false;

    let chars: Vec<char> = cmd.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        let ch = chars[i];

        if escaped {
            current_token.push(ch);
            escaped = false;
            i += 1;
            continue;
        }

        if ch == '\\' && !in_single_quote {
            escaped = true;
            i += 1;
            continue;
        }

        if ch == '\'' && !in_double_quote {
            in_single_quote = !in_single_quote;
            i += 1;
            continue;
        }

        if ch == '"' && !in_single_quote {
            in_double_quote = !in_double_quote;
            i += 1;
            continue;
        }

        if in_single_quote || in_double_quote {
            current_token.push(ch);
            i += 1;
            continue;
        }

        // Outside quotes: check for operators: &&, ||, ;, |
        if ch == '&' && i + 1 < len && chars[i + 1] == '&' {
            if !current_token.is_empty() {
                current_segment.push(std::mem::take(&mut current_token));
            }
            if !current_segment.is_empty() {
                segments.push(std::mem::take(&mut current_segment));
            }
            i += 2;
            continue;
        }

        if ch == '|' && i + 1 < len && chars[i + 1] == '|' {
            if !current_token.is_empty() {
                current_segment.push(std::mem::take(&mut current_token));
            }
            if !current_segment.is_empty() {
                segments.push(std::mem::take(&mut current_segment));
            }
            i += 2;
            continue;
        }

        if ch == ';' || ch == '|' {
            if !current_token.is_empty() {
                current_segment.push(std::mem::take(&mut current_token));
            }
            if !current_segment.is_empty() {
                segments.push(std::mem::take(&mut current_segment));
            }
            i += 1;
            continue;
        }

        if ch.is_whitespace() {
            if !current_token.is_empty() {
                current_segment.push(std::mem::take(&mut current_token));
            }
            i += 1;
            continue;
        }

        current_token.push(ch);
        i += 1;
    }

    if in_single_quote || in_double_quote {
        return Err(TokenizerError::UnclosedQuote);
    }

    if !current_token.is_empty() {
        current_segment.push(current_token);
    }
    if !current_segment.is_empty() {
        segments.push(current_segment);
    }

    Ok(segments)
}

pub fn normalize_executable(exe: &str) -> String {
    let name = exe.rsplit(['/', '\\']).next().unwrap_or(exe);
    let lower = name.to_ascii_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

pub fn resolve_git_subcommand(args: &[String]) -> Option<(&str, &[String])> {
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "-C"
            || arg == "-c"
            || arg == "--config-env"
            || arg == "--exec-path"
            || arg == "--git-dir"
            || arg == "--work-tree"
            || arg == "--namespace"
            || arg == "--super-prefix"
        {
            i += 2;
        } else if arg.starts_with('-') {
            i += 1;
        } else {
            return Some((arg.as_str(), &args[i + 1..]));
        }
    }
    None
}

pub fn is_forbidden_wrapper(norm_exe: &str) -> bool {
    matches!(
        norm_exe,
        "env"
            | "sudo"
            | "doas"
            | "su"
            | "eval"
            | "xargs"
            | "exec"
            | "command"
            | "builtin"
            | "nohup"
            | "timeout"
            | "nice"
            | "stdbuf"
            | "strace"
            | "ltrace"
    )
}

pub fn is_shell_executable(norm_exe: &str) -> bool {
    matches!(
        norm_exe,
        "bash" | "sh" | "zsh" | "dash" | "ksh" | "fish" | "csh" | "tcsh"
    )
}

/// Detects unsafe shell metacharacters (`>`, `<`, `||`, single `&`, `$(`, `` ` ``)
/// while permitting safe composition operators (`&&`, `;`, single `|`) outside quotes
/// and literal characters inside quotes.
pub fn detect_unsafe_shell_metachar(cmd: &str) -> Option<&'static str> {
    let chars: Vec<char> = cmd.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut escaped = false;

    while i < len {
        let ch = chars[i];
        if escaped {
            escaped = false;
            i += 1;
            continue;
        }
        if ch == '\\' && !in_single_quote {
            escaped = true;
            i += 1;
            continue;
        }
        if ch == '\'' && !in_double_quote {
            in_single_quote = !in_single_quote;
            i += 1;
            continue;
        }
        if ch == '"' && !in_single_quote {
            in_double_quote = !in_double_quote;
            i += 1;
            continue;
        }
        if in_single_quote {
            i += 1;
            continue;
        }
        if ch == '`' || (ch == '$' && i + 1 < len && chars[i + 1] == '(') {
            return Some("command substitution ('$(...)' / backticks)");
        }
        if in_double_quote {
            i += 1;
            continue;
        }
        if ch == '&' && i + 1 < len && chars[i + 1] == '&' {
            i += 2;
            continue;
        }
        if ch == '|' && i + 1 < len && chars[i + 1] == '|' {
            return Some("shell operator '||'");
        }
        if ch == '|' || ch == ';' {
            i += 1;
            continue;
        }
        if matches!(ch, '>' | '<') {
            return Some("shell redirection ('>' / '<')");
        }
        if ch == '&' {
            return Some("background/redirection operator '&'");
        }
        i += 1;
    }
    None
}

/// Checks for unsafe shell metacharacters (`>`, `<`, `||`, single `&`, `$(`, `` ` ``)
/// while permitting `&&`, `;`, and single `|` outside quotes and literal characters inside quotes.
pub fn has_unsafe_shell_metachars(cmd: &str) -> bool {
    detect_unsafe_shell_metachar(cmd).is_some()
}

/// Checks if any chained command segment invokes a shell or unsafe network/deletion binary.
pub fn has_unsafe_chained_executable(segments: &[Vec<String>]) -> bool {
    segments.iter().any(|seg| {
        seg.first().is_some_and(|exe| {
            let norm = normalize_executable(exe);
            matches!(norm.as_str(), "curl" | "wget" | "rm") || is_shell_executable(&norm)
        })
    })
}

#[path = "command_read_only.rs"]
mod read_only;
#[path = "command_task_guard.rs"]
mod task_guard;

pub use read_only::{explain_read_only_command_denial, is_safe_command_segment};
pub use task_guard::{
    is_active_task_file_path, is_active_task_file_shell_mutation,
    is_human_only_task_binding_segment,
};

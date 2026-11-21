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

fn is_safe_xgauntlet_subcommand(sub: &str) -> bool {
    matches!(
        sub,
        "--version"
            | "-V"
            | "--help"
            | "-h"
            | "status"
            | "telemetry"
            | "verify"
            | "doctor"
            | "check-evidence"
            | "check-spec"
            | "check-release"
            | "check-adr"
            | "check-architecture"
            | "handoff"
            | "lineage"
            | "checkpoint"
    )
}

fn is_safe_xgauntlet_invocation(args: &[String]) -> bool {
    let Some(sub) = args.first().map(|s| s.as_str()) else {
        return false;
    };
    if sub == "task" {
        return args.get(1).is_some_and(|task_sub| {
            matches!(task_sub.as_str(), "list" | "status" | "unbind" | "bind")
        });
    }
    is_safe_xgauntlet_subcommand(sub)
}

fn is_safe_cargo_run_xgauntlet(args: &[String]) -> bool {
    let mut i = 0;
    let mut targets_xgauntlet_cli = false;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--" {
            return targets_xgauntlet_cli && is_safe_xgauntlet_invocation(&args[i + 1..]);
        }
        if arg == "-p" || arg == "--package" {
            let Some(pkg) = args.get(i + 1) else {
                return false;
            };
            if pkg != "xgauntlet-cli" {
                return false;
            }
            targets_xgauntlet_cli = true;
            i += 2;
        } else if let Some(pkg) = arg
            .strip_prefix("--package=")
            .or_else(|| arg.strip_prefix("-p"))
        {
            if pkg != "xgauntlet-cli" {
                return false;
            }
            targets_xgauntlet_cli = true;
            i += 1;
        } else if matches!(
            arg,
            "-q" | "--quiet"
                | "--release"
                | "--locked"
                | "--offline"
                | "--frozen"
                | "-v"
                | "--verbose"
        ) {
            i += 1;
        } else {
            return false;
        }
    }
    false
}

fn is_safe_find_args(args: &[String]) -> bool {
    !args.iter().any(|a| {
        matches!(
            a.as_str(),
            "-delete"
                | "-exec"
                | "-execdir"
                | "-ok"
                | "-okdir"
                | "-fprint"
                | "-fprint0"
                | "-fprintf"
                | "-fls"
        ) || a.starts_with("-fprint")
            || a.starts_with("-exec")
            || a.starts_with("-ok")
    })
}

fn has_short_flag_char(arg: &str, needle: char) -> bool {
    arg.starts_with('-')
        && !arg.starts_with("--")
        && arg.len() > 1
        && arg[1..].chars().any(|c| c == needle)
}

fn is_safe_sort_args(args: &[String]) -> bool {
    for a in args {
        if a == "--" {
            break;
        }
        if a == "-o"
            || has_short_flag_char(a, 'o')
            || a == "--output"
            || a.starts_with("--output=")
            || a == "--compress-program"
            || a.starts_with("--compress-program=")
        {
            return false;
        }
    }
    true
}

fn is_safe_tree_args(args: &[String]) -> bool {
    for a in args {
        if a == "--" {
            break;
        }
        if a == "-o" || has_short_flag_char(a, 'o') || a == "--output" || a.starts_with("--output=")
        {
            return false;
        }
    }
    true
}

fn is_safe_uniq_args(args: &[String]) -> bool {
    let mut positional = 0usize;
    let mut i = 0usize;
    let mut after_double_dash = false;
    while i < args.len() {
        let a = args[i].as_str();
        if !after_double_dash && a == "--" {
            after_double_dash = true;
            i += 1;
            continue;
        }
        if !after_double_dash && a.starts_with('-') && a.len() > 1 {
            if matches!(
                a,
                "-f" | "-s" | "-w" | "--skip-fields" | "--skip-chars" | "--check-chars"
            ) {
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        positional += 1;
        if positional > 1 {
            return false;
        }
        i += 1;
    }
    true
}

fn is_safe_git_branch_args(args: &[String]) -> bool {
    if args.is_empty() {
        return true;
    }
    let mut list_mode = false;
    let mut i = 0usize;
    while i < args.len() {
        let a = args[i].as_str();
        if matches!(
            a,
            "-d" | "-D"
                | "--delete"
                | "-m"
                | "-M"
                | "--move"
                | "-c"
                | "-C"
                | "--copy"
                | "-f"
                | "--force"
                | "-u"
                | "--set-upstream-to"
                | "--unset-upstream"
                | "--edit-description"
                | "--create-reflog"
                | "-t"
                | "--track"
                | "--no-track"
        ) || a.starts_with("--set-upstream-to=")
            || a.starts_with("--track=")
        {
            return false;
        }

        if a == "--list" || a == "-l" {
            list_mode = true;
            i += 1;
            continue;
        }

        if matches!(
            a,
            "-a" | "--all"
                | "-r"
                | "--remotes"
                | "-v"
                | "-vv"
                | "--verbose"
                | "-q"
                | "--quiet"
                | "--show-current"
                | "--color"
                | "--no-color"
                | "--column"
                | "--no-column"
                | "--abbrev"
                | "--no-abbrev"
                | "-i"
                | "--ignore-case"
        ) || a.starts_with("--color=")
            || a.starts_with("--column=")
            || a.starts_with("--abbrev=")
            || a.starts_with("--format=")
            || a.starts_with("--sort=")
            || a.starts_with("--contains=")
            || a.starts_with("--no-contains=")
            || a.starts_with("--merged=")
            || a.starts_with("--no-merged=")
            || a.starts_with("--points-at=")
        {
            i += 1;
            continue;
        }

        if matches!(
            a,
            "--format"
                | "--sort"
                | "--contains"
                | "--no-contains"
                | "--merged"
                | "--no-merged"
                | "--points-at"
        ) {
            i += 2;
            continue;
        }

        // Combined short flags like `-av`, `-rv`, `-al` — allow only strictly read-only flag chars
        if a.starts_with('-') && !a.starts_with("--") && a.len() > 1 {
            let all_safe_short = a[1..].chars().all(|c| {
                if c == 'l' {
                    list_mode = true;
                }
                matches!(c, 'a' | 'r' | 'v' | 'q' | 'l' | 'i')
            });
            if !all_safe_short {
                return false;
            }
            i += 1;
            continue;
        }

        // Reject unknown long flags fail-closed
        if a.starts_with('-') {
            return false;
        }

        // Positional args are only safe glob patterns in explicit `--list` mode (otherwise they create branches!)
        if !list_mode {
            return false;
        }
        i += 1;
    }
    true
}

pub fn is_safe_command_segment(tokens: &[String]) -> bool {
    if tokens.is_empty() {
        return false;
    }
    let norm_exe = normalize_executable(&tokens[0]);
    match norm_exe.as_str() {
        "git" => {
            if let Some((sub, sub_args)) = resolve_git_subcommand(&tokens[1..]) {
                if sub_args
                    .iter()
                    .any(|a| a == "--output" || a.starts_with("--output=") || a == "--ext-diff")
                {
                    return false;
                }
                match sub {
                    "status" | "diff" | "log" | "show" | "ls-files" | "rev-parse" => true,
                    "branch" => is_safe_git_branch_args(sub_args),
                    _ => false,
                }
            } else {
                false
            }
        }
        "rg" => !tokens[1..].iter().any(|a| {
            a == "--pre"
                || a.starts_with("--pre=")
                || a == "--pre-glob"
                || a.starts_with("--pre-glob=")
        }),
        "find" => is_safe_find_args(&tokens[1..]),
        "sort" => is_safe_sort_args(&tokens[1..]),
        "tree" => is_safe_tree_args(&tokens[1..]),
        "uniq" => is_safe_uniq_args(&tokens[1..]),
        "grep" | "ls" | "pwd" | "echo" | "which" | "pytest" | "wc" | "head" | "tail" | "stat"
        | "file" | "cut" | "tr" | "jq" => true,
        "cargo" => match tokens.get(1).map(|s| s.as_str()) {
            Some("check" | "test" | "clippy" | "fmt") => true,
            Some("run") => is_safe_cargo_run_xgauntlet(&tokens[2..]),
            _ => false,
        },
        "npm" => {
            if tokens.len() > 1 {
                tokens[1] == "test"
                    || (tokens[1] == "run" && tokens.len() > 2 && tokens[2] == "test")
            } else {
                false
            }
        }
        "xgauntlet" => is_safe_xgauntlet_invocation(&tokens[1..]),
        "npx" if tokens.len() > 2 && tokens[1] == "xgauntlet" => {
            is_safe_xgauntlet_invocation(&tokens[2..])
        }
        _ => false,
    }
}

/// Produces a precise, actionable denial reason explaining exactly which command or
/// shell construct was rejected during `Task: NONE (Read-Only)`.
pub fn explain_read_only_command_denial(cmd: &str, segments: &[Vec<String>]) -> String {
    if let Some(meta) = detect_unsafe_shell_metachar(cmd) {
        return format!("Construct {meta} is not allowed during Task: NONE (Read-Only).");
    }

    for seg in segments {
        if seg.is_empty() || is_safe_command_segment(seg) {
            continue;
        }
        let exe = normalize_executable(&seg[0]);
        return match exe.as_str() {
            "find" => "Command 'find' with mutating/executing flags (-delete/-exec/-ok/-fprint*) is not allowed during Task: NONE (Read-Only).".into(),
            "sort" | "tree" | "uniq" | "rg" => format!(
                "Command '{exe}' with write or unsafe arguments is not allowed during Task: NONE (Read-Only)."
            ),
            "git" => {
                if let Some((sub, _)) = resolve_git_subcommand(&seg[1..]) {
                    format!(
                        "Command 'git {sub}' (or write flag) is not allowed during Task: NONE (Read-Only)."
                    )
                } else {
                    "Command 'git' is not allowed during Task: NONE (Read-Only).".into()
                }
            }
            _ => format!("Command '{exe}' is not allowed during Task: NONE (Read-Only)."),
        };
    }

    "Executing modifying commands without an active task is prohibited.".into()
}

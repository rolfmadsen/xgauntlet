//! Read-only command allowlist and denial explanation for `Task: NONE` mode.

use super::{detect_unsafe_shell_metachar, normalize_executable, resolve_git_subcommand};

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

fn is_safe_xgauntlet_topology_args(args: &[String]) -> bool {
    let Some(action) = args.first().map(|s| s.as_str()) else {
        return false;
    };
    if matches!(action, "--help" | "-h") {
        return true;
    }
    if !matches!(
        action,
        "outline" | "find" | "blast-radius" | "path" | "inspect" | "ascii" | "neighbors"
    ) {
        return false;
    }
    for a in &args[1..] {
        if a == "--" {
            break;
        }
        if a == "-o"
            || has_short_flag_char(a, 'o')
            || a == "--out"
            || a.starts_with("--out=")
            || a == "--output"
            || a.starts_with("--output=")
            || a == "--save"
            || a.starts_with("--save=")
            || a == "--write"
            || a.starts_with("--write=")
        {
            return false;
        }
    }
    true
}

fn is_safe_xgauntlet_invocation(args: &[String]) -> bool {
    let Some(sub) = args.first().map(|s| s.as_str()) else {
        return false;
    };
    if sub == "task" {
        return args
            .get(1)
            .is_some_and(|s| matches!(s.as_str(), "list" | "status"));
    }
    if sub == "topology" {
        return is_safe_xgauntlet_topology_args(&args[1..]);
    }
    is_safe_xgauntlet_subcommand(sub)
}

fn extract_cargo_run_xgauntlet_args(args: &[String]) -> Option<&[String]> {
    let mut i = 0;
    let mut targets_xgauntlet_cli = false;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--" {
            return targets_xgauntlet_cli.then_some(&args[i + 1..]);
        }
        if arg == "-p" || arg == "--package" {
            let pkg = args.get(i + 1)?;
            if pkg != "xgauntlet-cli" {
                return None;
            }
            targets_xgauntlet_cli = true;
            i += 2;
        } else if let Some(pkg) = arg
            .strip_prefix("--package=")
            .or_else(|| arg.strip_prefix("-p"))
        {
            if pkg != "xgauntlet-cli" {
                return None;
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
            return None;
        }
    }
    None
}

fn extract_xgauntlet_args(seg: &[String]) -> Option<&[String]> {
    let exe = normalize_executable(seg.first()?);
    match exe.as_str() {
        "xgauntlet" => Some(&seg[1..]),
        "npx" if seg.len() > 2 && seg[1] == "xgauntlet" => Some(&seg[2..]),
        "cargo" if seg.get(1).map(|s| s.as_str()) == Some("run") => {
            extract_cargo_run_xgauntlet_args(&seg[2..])
        }
        _ => None,
    }
}

fn is_safe_cargo_run_xgauntlet(args: &[String]) -> bool {
    extract_cargo_run_xgauntlet_args(args).is_some_and(is_safe_xgauntlet_invocation)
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
        if let Some(x_args) = extract_xgauntlet_args(seg) {
            if x_args.first().map(|s| s.as_str()) == Some("topology") {
                return "Command 'xgauntlet topology' with mutating subcommand or write flags is not allowed during Task: NONE (Read-Only); only read-only topology queries (outline, find, blast-radius, path, inspect, ascii, neighbors) are permitted.".into();
            }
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

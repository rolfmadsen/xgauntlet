//! Human-only `.xgauntlet/active_task` mutation and task-binding guards.

use super::normalize_executable;

/// Returns true if `path` targets `.xgauntlet/active_task` (normalizing slashes and `./`).
pub fn is_active_task_file_path(path: &str) -> bool {
    let replaced = path.trim().replace('\\', "/");
    let mut norm = replaced.as_str();
    while let Some(stripped) = norm.strip_prefix("./") {
        norm = stripped;
    }
    norm == ".xgauntlet/active_task" || norm.ends_with("/.xgauntlet/active_task")
}

fn is_task_bind_or_unbind_args(args: &[String]) -> bool {
    let i = args
        .iter()
        .position(|a| !a.starts_with('-'))
        .unwrap_or(args.len());
    args.get(i).is_some_and(|s| s == "task")
        && args
            .get(i + 1)
            .is_some_and(|s| matches!(s.as_str(), "bind" | "unbind"))
}

fn extract_npx_xgauntlet_args(args: &[String]) -> Option<&[String]> {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--" {
            i += 1;
            break;
        }
        if matches!(a, "-p" | "--package") {
            i += 2;
        } else if a.starts_with('-') {
            i += 1;
        } else {
            break;
        }
    }
    let norm = normalize_executable(args.get(i)?);
    (norm == "xgauntlet" || norm.starts_with("xgauntlet@")).then(|| &args[i + 1..])
}

fn extract_cargo_run_xgauntlet_args(args: &[String]) -> Option<&[String]> {
    if args.first().map(|s| s.as_str()) != Some("run") {
        return None;
    }
    let dash_pos = args.iter().position(|a| a == "--")?;
    let mut i = 1;
    while i < dash_pos {
        let a = args[i].as_str();
        let pkg = a.strip_prefix("--package=").or_else(|| {
            (a == "-p" || a == "--package")
                .then(|| args.get(i + 1).map(|s| s.as_str()))
                .flatten()
        });
        if pkg.is_some_and(|p| p != "xgauntlet-cli") {
            return None;
        }
        let bin = a.strip_prefix("--bin=").or_else(|| {
            (a == "--bin")
                .then(|| args.get(i + 1).map(|s| s.as_str()))
                .flatten()
        });
        if bin.is_some_and(|b| b != "xgauntlet") {
            return None;
        }
        i += if matches!(a, "-p" | "--package" | "--bin") {
            2
        } else {
            1
        };
    }
    Some(&args[dash_pos + 1..])
}

fn extract_node_xgauntlet_args(args: &[String]) -> Option<&[String]> {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--" {
            i += 1;
            break;
        }
        if matches!(a, "-e" | "--eval" | "-p" | "--print" | "-r" | "--require") {
            return None;
        }
        if !a.starts_with('-') {
            break;
        }
        i += 1;
    }
    let norm = normalize_executable(args.get(i)?);
    norm.contains("xgauntlet").then(|| &args[i + 1..])
}

/// Returns true if a tokenized command segment invokes human-only `xgauntlet task bind` or `task unbind`.
pub fn is_human_only_task_binding_segment(tokens: &[String]) -> bool {
    let Some(first) = tokens.first() else {
        return false;
    };
    let sub_args = match normalize_executable(first).as_str() {
        "xgauntlet" => Some(&tokens[1..]),
        "npx" => extract_npx_xgauntlet_args(&tokens[1..]),
        "cargo" => extract_cargo_run_xgauntlet_args(&tokens[1..]),
        "node" | "nodejs" => extract_node_xgauntlet_args(&tokens[1..]),
        _ => None,
    };
    sub_args.is_some_and(is_task_bind_or_unbind_args)
}

fn has_output_redirection_outside_single_quotes(cmd: &str) -> bool {
    let (mut in_single, mut in_double, mut escaped) = (false, false, false);
    for ch in cmd.chars() {
        if escaped {
            escaped = false;
        } else if ch == '\\' && !in_single {
            escaped = true;
        } else if ch == '\'' && !in_double {
            in_single = !in_single;
        } else if ch == '"' && !in_single {
            in_double = !in_double;
        } else if !in_single && ch == '>' {
            return true;
        }
    }
    false
}

/// Detects shell commands that directly mutate `.xgauntlet/active_task` (redirections, file mutators, inline scripts).
pub fn is_active_task_file_shell_mutation(cmd: &str, segments: &[Vec<String>]) -> bool {
    if !cmd.replace('\\', "/").contains(".xgauntlet/active_task") {
        return false;
    }
    let has_redir = has_output_redirection_outside_single_quotes(cmd);
    segments.iter().any(|seg| {
        let Some(first) = seg.first() else {
            return false;
        };
        let norm_exe = normalize_executable(first);
        let inline_script = matches!(
            norm_exe.as_str(),
            "python" | "python3" | "node" | "nodejs" | "perl" | "ruby" | "awk"
        ) && seg[1..]
            .iter()
            .any(|t| t.replace('\\', "/").contains(".xgauntlet/active_task"));
        let file_mutator = seg[1..].iter().any(|tok| {
            is_active_task_file_path(
                tok.trim_start_matches(|c: char| c.is_ascii_digit() || c == '>' || c == '&'),
            )
        }) && (has_redir
            || matches!(
                norm_exe.as_str(),
                "rm" | "mv"
                    | "cp"
                    | "touch"
                    | "tee"
                    | "truncate"
                    | "dd"
                    | "ln"
                    | "install"
                    | "chmod"
                    | "chown"
                    | "sed"
            ));
        inline_script || file_mutator
    })
}

//! Task management and worktree subcommand handlers for xGauntlet CLI.

use std::path::Path;

pub fn resolve_ws(workspace: &Path) -> std::path::PathBuf {
    if workspace.is_absolute() {
        workspace.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join(workspace)
    }
}

pub(crate) fn handle_task_command(command: &crate::TaskCommands) -> anyhow::Result<()> {
    match command {
        crate::TaskCommands::New {
            name,
            title,
            intent,
            purpose,
            domain,
            feature,
            subdir,
            scope,
            test_refs,
            workspace,
            force,
            json,
        } => {
            let options = xgauntlet_core::ScaffoldTaskOptions {
                name: name.clone(),
                title: title.clone(),
                intent: Some(intent.clone()),
                purpose: purpose.clone(),
                workspace: resolve_ws(workspace),
                force: *force,
            };
            let res = xgauntlet_core::TaskScaffolder::scaffold_with_targets(
                &options,
                domain.as_deref(),
                feature.as_deref(),
                subdir.as_deref(),
                scope,
                test_refs,
            )?;
            if *json {
                println!("{}", serde_json::to_string_pretty(&res)?);
            } else {
                crate::render::render_task_scaffold_summary(&res);
            }
        }
        crate::TaskCommands::Status {
            task,
            workspace,
            json,
        } => {
            let ws = resolve_ws(workspace);
            let telemetry = xgauntlet_core::inspect_task_telemetry(&ws, task.as_deref())?;
            if *json {
                println!("{}", serde_json::to_string_pretty(&telemetry)?);
            } else {
                crate::render::render_task_status_summary(&telemetry);
            }
        }
        crate::TaskCommands::List { workspace, json } => {
            let items = xgauntlet_core::list_workspace_tasks(&resolve_ws(workspace))?;
            if *json {
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                crate::render::render_task_list_summary(&items);
            }
        }
        crate::TaskCommands::Archive {
            task,
            all_done,
            dry_run,
            workspace,
            json,
        } => {
            let opts = xgauntlet_core::TaskArchiveOptions {
                workspace: resolve_ws(workspace),
                task_id: task.clone(),
                all_done: *all_done || task.is_none(),
                dry_run: *dry_run,
            };
            let res = xgauntlet_core::TaskScaffolder::archive_tasks(&opts)?;
            if *json {
                println!("{}", serde_json::to_string_pretty(&res)?);
            } else {
                render_task_archive_summary(&res);
            }
        }
        crate::TaskCommands::Bind {
            task,
            workspace,
            json,
        } => {
            let ws = resolve_ws(workspace);
            let canonical_id = xgauntlet_core::features::tasks::bind_active_task(&ws, task)?;
            if *json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "bound_task": canonical_id,
                        "workspace": ws,
                        "binding_file": ws.join(xgauntlet_core::features::tasks::ACTIVE_TASK_FILE),
                    }))?
                );
            } else {
                println!(
                    "📌 Bound active task '{}' to workspace '{}'",
                    canonical_id,
                    ws.display()
                );
            }
        }
        crate::TaskCommands::Unbind { workspace, json } => {
            let ws = resolve_ws(workspace);
            let removed = xgauntlet_core::features::tasks::unbind_active_task(&ws)?;
            if *json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "unbound": removed,
                        "workspace": ws,
                    }))?
                );
            } else if removed {
                println!("🔓 Unbound active task from workspace '{}'", ws.display());
            } else {
                println!("ℹ️  No worktree task binding present in '{}'", ws.display());
            }
        }
    }
    Ok(())
}

pub(crate) fn handle_worktree_command(command: &crate::WorktreeCommands) -> anyhow::Result<()> {
    let resolve_ws = |workspace: &std::path::Path| -> std::path::PathBuf {
        if workspace.is_absolute() {
            workspace.to_path_buf()
        } else {
            std::env::current_dir()
                .map(|c| c.join(workspace))
                .unwrap_or_else(|_| workspace.to_path_buf())
        }
    };

    match command {
        crate::WorktreeCommands::Create {
            task,
            branch,
            workspace,
            json,
        } => {
            let ws = resolve_ws(workspace);
            let res = xgauntlet_core::features::tasks::create_task_worktree(
                &ws,
                task,
                branch.as_deref(),
            )?;
            if *json {
                println!("{}", serde_json::to_string_pretty(&res)?);
            } else {
                println!(
                    "🌿 Created task worktree '{}' on branch '{}' (bound to '{}')",
                    res.worktree_path.display(),
                    res.branch,
                    res.bound_active_task
                );
            }
        }
    }
    Ok(())
}

pub fn render_task_archive_summary(res: &xgauntlet_core::TaskArchiveResult) {
    if res.dry_run {
        println!("[DRY RUN] Task archive preview:");
    } else {
        println!("📦 Task Archive Summary:");
    }
    if res.archived.is_empty() {
        println!(
            "   No terminal tasks eligible for archiving (skipped: {}).",
            res.skipped_count
        );
        return;
    }
    for entry in &res.archived {
        println!(
            "   • {} -> {}",
            entry.from_path.display(),
            entry.to_path.display()
        );
        if !entry.updated_specs.is_empty() {
            println!(
                "     Updated spec links: {}",
                entry.updated_specs.join(", ")
            );
        }
    }
}

//! Release version bump and transactional rollback workflow for xGauntlet CLI.

fn validate_wasm_toolchain(workspace: &std::path::Path) -> anyhow::Result<()> {
    let policy_crate = workspace.join("crates/gauntlet-policy-engine");
    if !policy_crate.is_dir() {
        return Ok(());
    }

    let cargo_check = std::process::Command::new("cargo")
        .arg("--version")
        .output();
    if cargo_check.is_err() || !cargo_check.as_ref().unwrap().status.success() {
        anyhow::bail!("Preflight failed: 'cargo' is not installed or available in PATH.");
    }

    let target_check = std::process::Command::new("rustc")
        .args([
            "--print",
            "target-libdir",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .output();
    match target_check {
        Ok(out) if out.status.success() => {
            let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !std::path::Path::new(&path_str).exists() {
                anyhow::bail!("Preflight failed: 'wasm32-unknown-unknown' target libdir does not exist ({path_str}). Run: rustup target add wasm32-unknown-unknown");
            }
        }
        _ => {
            anyhow::bail!("Preflight failed: Rust target 'wasm32-unknown-unknown' is not installed. Run: rustup target add wasm32-unknown-unknown");
        }
    }

    Ok(())
}

pub fn resolve_release_context(
    workspace: &std::path::Path,
    fallback_version: &str,
) -> (std::path::PathBuf, String) {
    let canonical_ws = crate::checkers::resolve_ws(workspace);
    let manifest_summary = match xgauntlet_core::extract_declared_versions(&canonical_ws) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("🛑 Failed to inspect manifests: {e}");
            std::process::exit(1);
        }
    };
    let current_version = manifest_summary
        .versions_by_source
        .values()
        .next()
        .cloned()
        .unwrap_or_else(|| fallback_version.to_string());
    (canonical_ws, current_version)
}

pub fn execute_release_workflow(
    workspace: &std::path::Path,
    current_version: &str,
    target_version: &str,
    dry_run: bool,
    no_archive: bool,
    json: bool,
) -> anyhow::Result<()> {
    let today = &xgauntlet_core::current_iso_utc()[..10];
    let branch = xgauntlet_core::features::checkpoint::git::get_current_branch(workspace)
        .unwrap_or_else(|_| "main".to_string());

    let (updated_files, archived_entries) = if dry_run {
        let mut dry_files = vec![
            "Cargo.toml (dry-run)".to_string(),
            "CHANGELOG.md (dry-run)".to_string(),
        ];
        if workspace.join("crates/gauntlet-policy-engine").is_dir() {
            dry_files.push("crates/xgauntlet-core/wasm/gauntlet_policy.wasm (dry-run)".to_string());
        }
        let dry_archive =
            xgauntlet_core::stage_done_tasks_for_release(workspace, true, no_archive)?;
        for rel in dry_archive.touched_relative_paths(workspace) {
            dry_files.push(format!("{rel} (dry-run)"));
        }
        (dry_files, dry_archive.archive_result().archived.clone())
    } else {
        // 1. Preflight toolchain validation
        validate_wasm_toolchain(workspace)?;

        // 2. Disk-staging backup of all candidate manifest and artifact files
        let candidates = xgauntlet_core::collect_release_backup_candidates(workspace);
        let backup_dir = workspace.join(format!(
            "target/.staging-backup-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        ));
        std::fs::create_dir_all(&backup_dir)?;

        let mut backed_up = Vec::new();
        for file in &candidates {
            if file.is_file() {
                if let Ok(rel) = file.strip_prefix(workspace) {
                    let dest = backup_dir.join(rel);
                    if let Some(parent) = dest.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if std::fs::copy(file, &dest).is_ok() {
                        backed_up.push((file.clone(), dest));
                    }
                }
            }
        }

        // 3. Execution closure with automatic rollback on error
        let mut archive_staging_guard: Option<xgauntlet_core::ReleaseArchiveStaging> = None;
        let result = (|| -> anyhow::Result<Vec<String>> {
            let mut modified = xgauntlet_core::update_manifest_versions(workspace, target_version)?;
            if xgauntlet_core::prepare_changelog_release(workspace, target_version, today)? {
                modified.push("CHANGELOG.md".to_string());
            }

            let staged_archive =
                xgauntlet_core::stage_done_tasks_for_release(workspace, false, no_archive)?;
            modified.extend(staged_archive.touched_relative_paths(workspace));
            archive_staging_guard = Some(staged_archive);

            // 4. Full WASM build against updated release workspace
            let policy_crate = workspace.join("crates/gauntlet-policy-engine");
            if policy_crate.is_dir() {
                let status = std::process::Command::new("cargo")
                    .args([
                        "build",
                        "-p",
                        "gauntlet-policy-engine",
                        "--target",
                        "wasm32-unknown-unknown",
                        "--release",
                    ])
                    .current_dir(workspace)
                    .status()
                    .map_err(|e| {
                        anyhow::anyhow!("Failed to spawn cargo build for wasm policy engine: {e}")
                    })?;

                if !status.success() {
                    anyhow::bail!(
                        "cargo build for gauntlet-policy-engine failed with exit code: {:?}",
                        status.code()
                    );
                }

                // 5. Bytecode validation and synchronization
                let source_wasm = workspace
                    .join("target/wasm32-unknown-unknown/release/gauntlet_policy_engine.wasm");
                if !source_wasm.is_file() {
                    anyhow::bail!(
                        "Compiled WASM binary does not exist at expected path: {}",
                        source_wasm.display()
                    );
                }

                let wasm_bytes = std::fs::read(&source_wasm)
                    .map_err(|e| anyhow::anyhow!("Failed to read compiled wasm artifact: {e}"))?;

                if wasm_bytes.len() < 8 || !wasm_bytes.starts_with(b"\0asm\x01\0\0\0") {
                    anyhow::bail!(
                        "Compiled artifact {} is not valid WebAssembly binary bytecode",
                        source_wasm.display()
                    );
                }

                let mut policy_engine =
                    xgauntlet_core::features::policy::WasmPolicyEngine::from_wasm_bytes(
                        &wasm_bytes,
                    )
                    .map_err(|e| {
                        anyhow::anyhow!(
                            "Compiled WebAssembly policy bytecode failed module validation: {e}"
                        )
                    })?;

                let wasm_ver = policy_engine.get_policy_version().map_err(|e| {
                    anyhow::anyhow!(
                        "Failed to query get_policy_version from compiled wasm module: {e}"
                    )
                })?;

                let clean_target = target_version.trim().trim_start_matches(['v', 'V']);
                if wasm_ver != clean_target {
                    anyhow::bail!("Compiled WebAssembly policy bytecode version ({wasm_ver}) does not match target release version ({clean_target})");
                }

                let dest_wasm = workspace.join("crates/xgauntlet-core/wasm/gauntlet_policy.wasm");
                if let Some(parent) = dest_wasm.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(&source_wasm, &dest_wasm).map_err(|e| {
                    anyhow::anyhow!("Failed to synchronize gauntlet_policy.wasm: {e}")
                })?;

                modified.push("crates/xgauntlet-core/wasm/gauntlet_policy.wasm".to_string());
            }

            // Sync Cargo.lock with bumped manifests before computing pre-manifest digest
            if workspace.join("Cargo.lock").is_file() {
                let status = std::process::Command::new("cargo")
                    .arg("check")
                    .current_dir(workspace)
                    .status()
                    .map_err(|e| {
                        anyhow::anyhow!(
                            "Failed to execute cargo check during Cargo.lock synchronization: {e}"
                        )
                    })?;
                if !status.success() {
                    anyhow::bail!(
                        "cargo check failed during Cargo.lock synchronization with exit code {:?}",
                        status.code()
                    );
                }
                if !modified.iter().any(|f| f == "Cargo.lock") {
                    modified.push("Cargo.lock".to_string());
                }
            }

            // 6. Automatic verification and evidence sealing for the bumped release state
            let has_config = workspace.join("gauntlet.toml").is_file()
                || workspace.join("gauntlet.json").is_file();
            if has_config {
                let verify_options = xgauntlet_core::GauntletOptions {
                    task_id: xgauntlet_core::resolve_active_task_id(workspace),
                    save_evidence: true,
                    layers: None,
                    allow_incomplete: false,
                };
                let outcome = if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    tokio::task::block_in_place(|| {
                        handle.block_on(xgauntlet_core::execute_gauntlet_pipeline(
                            workspace,
                            &verify_options,
                        ))
                    })
                } else {
                    tokio::runtime::Runtime::new()
                        .map_err(|e| anyhow::anyhow!("Failed to initialize tokio runtime: {e}"))?
                        .block_on(xgauntlet_core::execute_gauntlet_pipeline(
                            workspace,
                            &verify_options,
                        ))
                }?;

                if outcome.report.verdict == xgauntlet_core::VerificationVerdict::Failed {
                    let diags = outcome
                        .report
                        .diagnostics
                        .iter()
                        .map(|d| format!("[{}] {}: {}", d.tool_name, d.file_path, d.message))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let failed_checks = outcome
                        .report
                        .checks
                        .iter()
                        .filter(|c| !c.passed && !c.optional)
                        .map(|c| format!("Check '{}' failed (exit {})", c.name, c.exit_code))
                        .collect::<Vec<_>>()
                        .join("\n");
                    anyhow::bail!("Gauntlet verification failed during release bump auto-sealing:\n{diags}\n{failed_checks}");
                }

                if workspace.join("verification-report.json").is_file() {
                    modified.push("verification-report.json".to_string());
                }
                if workspace.join("evidence.md").is_file() {
                    modified.push("evidence.md".to_string());
                }
            }

            // 7. Release gatekeeper validation (manifest harmony, changelog, wasm bytecode, formatting, ADRs)
            let release_options = xgauntlet_core::ReleaseReadinessOptions {
                workspace: workspace.to_path_buf(),
                allow_unreleased: false,
                strict: true,
                in_flight_staging: true,
            };
            let report = xgauntlet_core::check_release_readiness(&release_options)?;
            if !report.is_ready {
                let errs = report
                    .diagnostics
                    .iter()
                    .map(|d| format!("{}: {}", d.file_path, d.message))
                    .collect::<Vec<_>>()
                    .join("; ");
                anyhow::bail!("Release readiness gatekeeper failed: {errs}");
            }

            Ok(modified)
        })();

        match result {
            Ok(modified) => {
                // Slet deterministisk disk-backup ved succes
                let _ = std::fs::remove_dir_all(&backup_dir);
                let archived = archive_staging_guard
                    .as_ref()
                    .map(|s| s.archive_result().archived.clone())
                    .unwrap_or_default();
                (modified, archived)
            }
            Err(err) => {
                // Transaktionel Rollback: Gendan alle filer til den uændrede tilstand
                eprintln!("\n🛑 \x1b[31;1mRelease bump operation failed: {err}\x1b[0m");
                eprintln!("🔄 \x1b[33mRolling back all modified manifests and artifacts from staging backup...\x1b[0m");
                if let Some(ref staged) = archive_staging_guard {
                    staged.rollback();
                }
                for (orig, backup) in &backed_up {
                    if backup.is_file() {
                        let _ = std::fs::copy(backup, orig);
                    }
                }
                let _ = std::fs::remove_dir_all(&backup_dir);
                eprintln!("✅ \x1b[32mWorking tree successfully restored to clean pre-bump state without git reset.\x1b[0m\n");
                return Err(err);
            }
        }
    };

    let git_instructions = if dry_run {
        xgauntlet_core::generate_release_git_instructions(target_version, &branch)
    } else {
        xgauntlet_core::generate_release_git_instructions_with_files(
            target_version,
            &branch,
            &updated_files,
        )
    };

    if json {
        let res = serde_json::json!({
            "previous_version": current_version,
            "target_version": target_version,
            "branch": branch,
            "dry_run": dry_run,
            "no_archive": no_archive,
            "updated_files": updated_files,
            "archived_tasks": archived_entries,
            "git_instructions": git_instructions,
        });
        println!("{}", serde_json::to_string_pretty(&res)?);
    } else {
        println!("\n=== \x1b[1m🚀 xGauntlet Semantic Release Manager\x1b[0m ===");
        println!("Previous Version: \x1b[33m{}\x1b[0m", current_version);
        println!("Target Version:   \x1b[32;1mv{}\x1b[0m", target_version);
        println!("Target Branch:    {}", branch);
        if dry_run {
            println!("Mode:             \x1b[33mDRY RUN (no files modified)\x1b[0m\n");
        } else {
            println!("Updated Files:    {} file(s)", updated_files.len());
            for f in &updated_files {
                println!("   + {}", f);
            }
            println!();
        }
        if !archived_entries.is_empty() {
            println!("Archived Tasks:   {} DONE task(s)", archived_entries.len());
        }

        println!(
            "📋 \x1b[1mUdfør følgende Git-kommandoer for at forsegle og publicere releasen:\x1b[0m"
        );
        println!("```bash\n{}\n```\n", git_instructions);
    }

    Ok(())
}

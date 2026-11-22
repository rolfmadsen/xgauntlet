---
type: Task Package
title: "Task 109: Sikker Multi-Root Workspace-Opløsning for Antigravity workspacePaths"
description: "Udvid resolve_effective_workspace med sikker, målrettet multi-root workspace-opløsning for Antigravity workspacePaths, så filoperationer mod et sekundært åbent repository evalueres mod dets egen xGauntlet-policy og task-kontekst i stedet for 4036."
status: draft
intent: enhancement
feature: adapters
spec_ref: "specs/adapters.md"
generated: { by: process:antigravity-task-init, at: "2026-11-22T15:40:00Z" }
tags: [adapters, antigravity, multi-root, workspace, policy, security]
scope:
  - "tasks/109-multi-root-workspace-resolution-for-antigravity.md"
  - "crates/xgauntlet-core/src/features/adapters/workspace.rs"
  - "crates/xgauntlet-core/src/features/adapters/antigravity/workspace.rs"
  - "crates/xgauntlet-core/src/features/adapters/antigravity/mod.rs"
  - "crates/xgauntlet-core/src/features/adapters/models.rs"
  - "specs/adapters.md"
  - "docs/adr/0014-worktree-isolated-multi-agent-and-subagent-supervision.md"
test_refs:
  - "crates/xgauntlet-core/tests/task_109_multi_root_workspace_test.rs"
  - "crates/xgauntlet-core/tests/multi_agent_worktree_test.rs"
  - "crates/xgauntlet-core/tests/antigravity_adapter_test.rs"
---

# Task 109: Sikker Multi-Root Workspace-Opløsning for Antigravity `workspacePaths`

**Status**: `DRAFT`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-22`

---

## 🎯 Formål

Muliggør sikker, isoleret policy-evaluering i Antigravity multi-root workspaces (f.eks. når både `/home/rolfmadsen/Github/kant` og `/home/rolfmadsen/Github/xgauntlet` er åbne i samme session).

I dag låser `crates/xgauntlet-core/src/features/adapters/workspace.rs` (`resolve_effective_workspace`) ubetinget `effective_ws` til primary CWD (`kant`), fordi øvrige entries i `workspacePaths` ikke deler `.git` common-dir. Derfor afvises selv harmløse `read_file`- og `tasks/*.md`-skrivninger mod et sekundært åbent repo med `reason_code: 4036` (`Absolute paths are prohibited in workspace authorization`), mens tool-kaldet rettelig bør evalueres mod det sekundære repos **egen** `EnforcementContext`, aktive opgave og `scope`.

---

## 📋 Acceptance Criteria

- [ ] **AC1 (Target-matchet Multi-Root Opløsning via `workspacePaths`)**: Når Antigravity `PreToolUse`-payloaden indeholder flere åbne rødder i `workspacePaths`, og en `ReadFile`/`WriteFile`-handlings normaliserede absolutte målsti ligger strengt inden for en sekundær rod i `workspacePaths` (og uden for primary `workspace` og dets linked worktrees), opløser `resolve_effective_workspace` / `AntigravityAdapter` denne sekundære rod som `effective_ws` for den pågældende evaluering (forudsat at roden eksisterer, er en gyldig mappe/workspace, og stien ikke indeholder `..`-traversal eller symlink-escape ud af roden).
- [ ] **AC2 (Fuld Policy- & Task-Isolation i Sekundært Repo)**: `EnforcementContext::from_workspace(&secondary_ws, false)` udledes udelukkende fra det sekundære repo:
  - `read_file` mod sekundært repo tillades (`2000`).
  - `write_file` til `tasks/*.md` i sekundært repo tillades under `Task: NONE` (`2001`), mens `write_file` til kildekode (`src/**`, `crates/**`) i sekundært repo under `Task: NONE` fortsat **afvises (`4031`)**.
  - Ved aktiv task i sekundært repo håndhæves det sekundære repos egen `scope` (`4037` uden for scope) — primary-repoets aktive task eller scope må ALDRIG lække over i det sekundære repo.
- [ ] **AC3 (Fail-Closed mod Ikke-Tilknyttede Stier & Spoofing)**: Stier uden for samtlige entries i `workspacePaths` (f.eks. `/etc/passwd`, `~/.ssh/...`, eller et tredje ikke-åbent repo), enhver `..`-traversal, samt `PreInvocation` uden `toolCall`-mål eller ikke-Antigravity `cwd`-spoofing forbliver strengt **fail-closed (`4036` / `4031`)**; eksisterende ADR 0006/0014 worktree-garantier bevares 100%.
- [ ] **AC4 (ADR 0014 Addendum, `specs/adapters.md` & Tests)**: Dokumentér multi-root tillidsgrænsen som et addendum i `docs/adr/0014-worktree-isolated-multi-agent-and-subagent-supervision.md`, opdatér `specs/adapters.md`, og tilføj dækkende testscenarier i `crates/xgauntlet-core/tests/task_109_multi_root_workspace_test.rs`.

---

## 🚫 Must NOT

- Må **IKKE** tillade en aktiv opgave i Repo A at godkende kildekode-skrivning i Repo B (ingen cross-repo scope-lækage).
- Må **IKKE** tillade `..`-traversal, symlink-escapes eller adgang til filsystemstier uden for eksplicit åbne `workspacePaths`.
- Må **IKKE** svække ADR 0006 (`EnforcementContext` udledes stadig rent deterministisk fra filsystemet, aldrig fra caller-payload-parametre) eller bryde eksisterende worktree-tests i `multi_agent_worktree_test.rs`.
- Må **IKKE** foretage remote publication (`git push`) eller destruktive git-operationer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-22: Oprettet draft-opgavepakke for sikker multi-root workspace-opløsning i Antigravity `workspacePaths`.

---

## 🧪 Verifikation

- **RED Test-hypotese**: `AntigravityAdapter::handle_hook` kaldt med primary CWD `repo_a`, `workspacePaths: [repo_a, repo_b]` og `write_to_file` mod `repo_b/tasks/106-test.md` afvises i dag med `4036`; efter rettelse evalueres kaldet mod `repo_b` (`2001` for `tasks/*.md`, `4031` for `repo_b/src/lib.rs` under `Task: NONE`), mens stier uden for `workspacePaths` fortsat afvises med `4036`.
- `xgauntlet check-spec -t 109`
- `cargo test -p xgauntlet-core --test task_109_multi_root_workspace_test`
- `cargo test -p xgauntlet-core --test multi_agent_worktree_test`
- `cargo test -p xgauntlet-core --test antigravity_adapter_test`
- `cargo run -p xgauntlet-cli -- verify`

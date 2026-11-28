---
type: Task Package
title: "Task 108: Human-Only task bind/unbind Policy & Safe Primary Checkout Fallback"
description: "Spær xgauntlet task bind og task unbind som human-only i gauntlet-policy-engine for at lukke cross-task scope-escape, behold task list/status som read-only, og indfør sikker deterministisk fallback i resolve_active_task_path ved terminal active_task i primary checkout med præcis én ACTIVE task (ADR 0014 addendum)."
status: done
intent: enhancement
feature: tasks
spec_ref: "specs/tasks.md"
generated: { by: process:antigravity-task-init, at: "2026-11-22T15:40:00Z" }
tags: [security, policy, wasm, tasks, worktree, adr-0014]
scope:
  - "tasks/108-human-only-task-bind-and-safe-primary-fallback.md"
  - "crates/gauntlet-policy-engine/src/command.rs"
  - "crates/gauntlet-policy-engine/src/lib.rs"
  - "crates/xgauntlet-core/wasm/gauntlet_policy.wasm"
  - "crates/xgauntlet-core/src/features/tasks/parser.rs"
  - "crates/xgauntlet-core/src/features/adapters/mod.rs"
  - "specs/tasks.md"
  - "specs/adapters.md"
  - "docs/adr/0014-worktree-isolated-multi-agent-and-subagent-supervision.md"
test_refs:
  - "crates/xgauntlet-core/tests/task_108_human_only_bind_and_fallback_test.rs"
  - "crates/xgauntlet-core/tests/policy_engine_test.rs"
  - "crates/xgauntlet-core/tests/multi_agent_worktree_test.rs"
  - "crates/xgauntlet-core/tests/hook_policy_and_telemetry_test.rs"
---

# Task 108: Human-Only `task bind`/`unbind` Policy & Safe Primary Checkout Fallback

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-22`

---

## 🎯 Formål

Luk sikkerhedshullet fra Task 100, hvor en AI-agent kan udføre `xgauntlet task bind` eller `xgauntlet task unbind` autonomt via `run_command` og derved skifte til en anden aktiv opgaves `scope` (cross-task scope-escape), samtidig med at ergonomien i primary checkout bevares gennem et deterministisk, fail-closed fallback (dokumenteret som et addendum til ADR 0014):

1. **Luk cross-task scope-escape i WASM Policy Component (`gauntlet-policy-engine`)**: `task bind` og `task unbind` skal blokeres for agenter **både** under `Task: NONE` (`has_active_task == false`) og under en aktiv opgave (`has_active_task == true`), uanset om kommandoen kaldes som `xgauntlet`, `npx xgauntlet` eller `cargo run -p xgauntlet-cli --`. Kun brugeren i sin egen terminal må ændre `.xgauntlet/active_task`. Read-only `xgauntlet task list` og `xgauntlet task status` forbliver tilladt.
2. **Sikker deterministisk fallback i `resolve_active_task_path`**: Når `.xgauntlet/active_task` peger på en opgave med **terminal** status (`DONE`, `COMPLETED`, `DEPRECATED`, `SUPERSEDED`, `REJECTED`) i **primary checkout** (ikke et linked `git worktree`), OG der findes **præcis én (`== 1`)** `ACTIVE` opgave i `tasks/**`, falder `resolve_active_task_path` deterministisk tilbage til den ene aktive opgave. I linked worktrees, ved `>= 2` aktive opgaver, ved `0` aktive opgaver eller ved manglende/ukendt/ikke-terminal binding forbliver opløsningen strengt **fail-closed (`None`)**.

---

## 📋 Acceptance Criteria

- [x] **AC1 (Human-only `task bind` / `task unbind` & `.xgauntlet/active_task` i WASM Policy Engine)**: I `crates/gauntlet-policy-engine/src/command.rs` og `lib.rs` (samt rekompileret `crates/xgauntlet-core/wasm/gauntlet_policy.wasm`) afvises `task bind` og `task unbind` (via `xgauntlet`, `npx [flags] xgauntlet`, `cargo run ... --`, `node ...xgauntlet.js ...`, samt i sammensatte kæder) og direkte mutationer af `.xgauntlet/active_task` (via `WriteFile` uanset `allowed_scopes` eller shell-kommandoer/redirections/inline-fortolkere) med `DecisionVerdict::Deny` og `reason_code: 4041` **både** når `has_active_task == false` og når `has_active_task == true`, med klar human-only fejlforklaring og terminal-recovery-besked i `crates/xgauntlet-core/src/features/adapters/mod.rs` (hvor `format_recovery_hint_for_workspace` aldrig må overskrive `4041` med stale-binding-tekst, og `4031..=4032` præciserer at kun brugeren må køre `xgauntlet task bind`).
- [x] **AC2 (Bevarelse af read-only `task list` / `task status`)**: `xgauntlet task list` og `xgauntlet task status` (samt `npx xgauntlet` / `cargo run -p xgauntlet-cli --`) forbliver tilladt via `is_safe_xgauntlet_invocation` både uden aktiv task (`has_active_task == false`) og med aktiv task.
- [x] **AC3 (Sikker deterministisk fallback i `resolve_active_task_path`)**: I `crates/xgauntlet-core/src/features/tasks/parser.rs` falder `resolve_active_task_path` tilbage til den eneste `ACTIVE` task, **hvis og kun hvis**:
  - (a) workspacet er primary checkout (detekteret lokalt via `!workspace.join(".git").is_file()`, altså ikke et linked `git worktree`),
  - (b) `.xgauntlet/active_task` peger på en eksisterende opgave med terminal status (`Done`, `Completed`, `Deprecated`, `Superseded`, `Rejected`), og
  - (c) antallet af `ACTIVE` opgaver i `tasks/**` er præcis `1`.
  - `inspect_stale_task_binding` forbliver uændret og sideeffektfri, så `xgauntlet doctor` fortsat advarer om stale `.xgauntlet/active_task`. I linked `git worktrees`, ved `>= 2` aktive opgaver eller ved manglende/korrupt/ikke-terminal binding returneres fortsat `None` (fail-closed).
- [x] **AC4 (ADR 0014 Addendum, Living Specs & Opdaterede Tests)**: Tilføj addendum til `docs/adr/0014-worktree-isolated-multi-agent-and-subagent-supervision.md`, synkronisér `specs/tasks.md` og `specs/adapters.md`, tilføj dedikeret testsuite `crates/xgauntlet-core/tests/task_108_human_only_bind_and_fallback_test.rs`, opdatér de berørte Task 100-assertions i `policy_engine_test.rs`, `hook_policy_and_telemetry_test.rs` og `multi_agent_worktree_test.rs` (`test_task_100_ac2_stale_binding_diagnostics_and_recovery_hints` til fail-closed 2-aktive-opgaver scenarie), og bekræft at `multi_agent_worktree_test.rs` passerer.

---

## 🚫 Must NOT

- Må **IKKE** tillade en agent (hverken ved `Task: NONE` eller aktiv task) at ændre `.xgauntlet/active_task` via `xgauntlet task bind` / `unbind` (heller ikke via `WriteFile` eller wrappers).
- Må **IKKE** falde tilbage på tværs af opgaver i et linked `git worktree` eller når der findes `>= 2` aktive opgaver i `tasks/**` (bevar ADR 0014 single-writer isolation).
- Må **IKKE** efterlade en forældet `crates/xgauntlet-core/wasm/gauntlet_policy.wasm` ude af sync med Rust-kilden i `gauntlet-policy-engine`.
- Må **IKKE** foretage remote publication (`git push`) eller destruktive git-operationer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-22: Oprettet draft-opgavepakke for human-only spærring af `task bind`/`unbind` og sikker deterministisk primary-checkout fallback under ADR 0014 addendum.
- 2026-11-22: Aktiveret som ACTIVE med dedikeret `reason_code: 4041` for human-only `task bind`/`unbind` og direkte `WriteFile`/shell-mutation af `.xgauntlet/active_task`, sideeffektfri `doctor`-kompatibel primary-fallback (`!workspace.join(".git").is_file()`), samt tilretning af AC4-testsuiten.
- 2026-11-22: Implementeret, rekompileret WASM policy-komponent, bestået alle 6 obligatoriske verifikationslag (`architecture`, `format`, `lint`, `unit`, `npm`, `invariants`) og forseglet som `DONE`.

---

## 🧪 Verifikation

- **RED Test-hypoteser**:
  1. `gauntlet_policy_engine::evaluate` tillader i dag `xgauntlet task bind --task 089` og `xgauntlet task unbind` både med og uden aktiv task; efter ændring afvises begge med `DecisionVerdict::Deny`.
  2. `resolve_active_task_path` i primary checkout med terminal `.xgauntlet/active_task` og præcis 1 `ACTIVE` task returnerer i dag `None`; efter ændring returneres den ene `ACTIVE` task, mens linked worktree eller 2 aktive tasks fortsat returnerer `None`.
- `xgauntlet check-spec -t 108`
- `cargo test -p gauntlet-policy-engine`
- `cargo test -p xgauntlet-core --test task_108_human_only_bind_and_fallback_test`
- `cargo test -p xgauntlet-core --test policy_engine_test`
- `cargo test -p xgauntlet-core --test multi_agent_worktree_test`
- `cargo test -p xgauntlet-core --test hook_policy_and_telemetry_test`
- `cargo run -p xgauntlet-cli -- verify`

---
type: Task Package
title: "Task 104: Ergonomisk read-only policy for subagenter og Task: NONE i Antigravity PreToolUse-hook"
description: "Udvider xgauntlet hook antigravity med en sikker, komponerbar read-only allowlist (find uden -exec/-delete, wc, head, tail, git ls-files/log/diff/status, jq, xgauntlet --version/check-*), præcise Recovery-beskeder og verifikation af Antigravitys subagent-payload, så research-subagenter og discovery-sessioner ikke lammes under Task: NONE."
status: active
intent: enhancement
feature: adapters
spec_ref: "specs/adapters.md"
generated: { by: process:antigravity-task-init, at: "2026-11-21T17:48:00Z" }
tags: [hooks, antigravity, subagents, read-only, policy, dx]
scope:
  - "tasks/104-antigravity-subagent-read-only-policy.md"
  - "crates/gauntlet-policy-engine/src/**"
  - "crates/xgauntlet-core/wasm/gauntlet_policy.wasm"
  - "crates/xgauntlet-core/src/features/adapters/**"
  - "specs/adapters.md"
  - "docs/adr/0014-worktree-isolated-multi-agent-and-subagent-supervision.md"
test_refs:
  - "crates/xgauntlet-core/tests/task_104_read_only_policy_test.rs"
  - "crates/xgauntlet-core/tests/policy_engine_test.rs"
---

# Task 104: Ergonomisk read-only policy for subagenter og Task: NONE i Antigravity PreToolUse-hook

**Status**: `ACTIVE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-21`

## 🎯 Formål
Udvid `xgauntlet hook antigravity` og WASM Policy Component (`gauntlet-policy-engine`) med en sikker, komponerbar read-only allowlist, præcise handlingsorienterede `Reason`/`Recovery`-beskeder og tolerant subagent-payload-parsing under `Task: NONE`, så `research`-subagenter og discovery-sessioner ikke lammes uden at svække fail-closed sikkerheden.

### Problemstilling & Observeret Evidens (`xgauntlet v0.16.1`)
Ved brug af Antigravity `research`-subagenter (samt hovedagent i discovery/query-mode) i et projekt uden aktiv opgave (`Task: NONE`, `Phase: SPEC`) blokerer `xgauntlet hook antigravity` (`PreToolUse`, `matcher: "*"`) en række helt ufarlige read-only inspektionskommandoer som muterende kommandoer:

Observerede blokeringer i rigtig session (`kant`-repo, 2026-11-21):
1. **Harmløse read-only kommandoer blokeret som `"Executing modifying commands without an active task is prohibited"`:**
   - `find src -name '*.rs' -type f` (uden `-exec` eller `-delete`)
   - `wc -l <fil>`
   - `git ls-files src/`
   - `wc -l -c <fil> && grep ...` og `ls ...; find ...` (kædede read-only kommandoer)
   - `xgauntlet --version` (selv xGauntlets egen read-only CLI)
2. **Vildledende `Recovery`-beskeder skaber spildte trial-and-error-runder:**
   - En `research`-subagent brugte 4 runder (6 fejlede tool-kald) på at gætte sig frem til, at kun enkeltstående `ls`, `grep` og `rg` var tilladt.
   - `Recovery` henviste generisk til `Adhere to active task scope and invariants in CONTEXT.md and spec.md` (selvom en `research`-subagent er read-only og ikke *kan* oprette/aktivere en opgave) eller `Destructive operations and remote push are strictly prohibited by ADR 0003` ved flerlinje-kommandoer.
3. **Subagent-kontekst:**
   - Hooken behandlede `research`-subagenter identisk med hovedagenten. Det skal verificeres empirisk, om Antigravitys `PreToolUse` JSON-payload udsender et felt for subagent-identitet (`agent_type`, `is_subagent`, `parent_conversation_id` e.l.), og politikken skal fungere gnidningsfrit uanset hvad.

### Afgrænsning (Uden for scope)
- Antigravitys egen subagent-sandbox mounter kun subagentens egen `brain/<subagent-id>/`-mappe i `run_command` (ikke parent-agentens `.user_uploaded/`). Det er en Antigravity-platformbegrænsning og **ikke** en xGauntlet-fejl.

---

## 📋 Acceptance Criteria

- [ ] **AC1 - Udvidet read-only allowlist under `Task: NONE`:**
  - `xgauntlet hook antigravity` tillader følgende sikre read-only kommandoer under `Task: NONE`:
    - Fil-/tekstinspektion: `ls`, `grep`, `rg`, `wc`, `head`, `tail`, `stat`, `file`, `sort`, `uniq`, `cut`, `tr`, `tree`, `jq` (forudsat ingen in-place/write-flag som `sort -o` / `--output`).
    - Sikker `find`: tilladt når argumentlisten **ikke** indeholder muterende/eksekverende flag (`-delete`, `-exec`, `-execdir`, `-ok`, `-okdir`, `-fprint`, `-fprint0`, `-fprintf`, `-fls`).
    - Read-only `git`: `git status`, `git diff` (uden `--output`), `git log`, `git show`, `git ls-files`, `git rev-parse`, `git branch --list` / `git branch` (uden oprettelses-/sletteflag).
    - Read-only `xgauntlet`: `xgauntlet --version`, `xgauntlet -V`, `xgauntlet status`, `xgauntlet telemetry`, `xgauntlet check-architecture`, `xgauntlet check-spec`, `xgauntlet check-release`.
- [ ] **AC2 - Kompositionsvalidering af pipelines (`|`) og kæder (`&&`, `;`) i read-only mode:**
  - En sammensat kommando som `find src -name '*.rs' -type f | sort` eller `ls -la dir && grep -n foo bar` godkendes under `Task: NONE`, hvis og **kun** hvis *samtlige* delkommandoer enkeltvis består read-only allowlisten.
  - Enhver redirection (`>`, `>>`, `1>`, `2>`, `&>`, `tee`), command substitution (`$(...)`, backticks), execution wrapper (`xargs`, `eval`, `env`, `sh -c`, `bash -c`) eller ukendt/muterende delkommando (f.eks. `ls && rm foo` eller `find . -delete`) afvises fortsat **fail-closed**.
- [ ] **AC3 - Præcise, handlingsorienterede `Reason` + `Recovery` fejlbeskeder:**
  - Ved blokering i `Task: NONE` oplyser stderr eksakt *hvilken* kommando eller konstruktion der blev afvist (f.eks. `Command 'python3' is not allowed during Task: NONE (Read-Only)`), samt en kort liste over tilladte read-only alternativer (`read_file, ls, find (read-only), grep, rg, wc, head, tail, jq, git status/diff/log/ls-files`).
  - `Newline injection` og wrapper-blokeringer giver en konkret Recovery-besked (f.eks. `"Pass a single-line command without embedded newlines"`), ikke en generisk `"remote push"`-besked.
- [ ] **AC4 - Verifikation af Antigravity subagent-payload:**
  - Dokumenter empirisk hvilke felter Antigravity faktisk sender på stdin til `PreToolUse` for både hovedagent og `research`-subagent.
  - Hvis et subagent-felt findes, skal hook-parseren deserialisere det (tolerant med `#[serde(default)]`) og inkludere det i diagnostik/policy. Hvis feltet ikke findes i Antigravity, dokumenteres det i ADR/docs, så AC1–AC3 udgør den garanterede løsning.

---

## 🚫 Must NOT
- Må **IKKE** slække på fail-closed sikkerheden: `write_file`, `edit_file`, `rm`, `mv`, `cp`, `chmod`, `python3`/`node`/`ruby`/`perl`, `cargo` build-scripts, shell redirection (`>`/`>>`), `$(...)`/backticks, `xargs`, `git commit`, `git push` og `git reset --hard` skal fortsat blokeres i `Task: NONE`.
- Må **IKKE** åbne for omgåelse via skrive-flag på ellers read-only binære (`find -exec`, `find -delete`, `find -fprint*`, `git diff --output=...`, `sort -o ...`, `sed -i`).
- Må **IKKE** bryde eksisterende ADR 0003-invarianter eller eksisterende hook-accepttests.

---

## 📝 Revisions
- 2026-11-21: Oprettet draft-opgavepakke på baggrund af observerede `research`-subagent blokeringer i `kant` med `xgauntlet v0.16.1`.
- 2026-11-21: Aktiveret Task 104 med OKF v0.2 `feature`, `spec_ref`, `scope` og `test_refs`; afklaret lukning af `safe_prefixes`-omgåelse (`git diff --output=...`), ekstra skriveflag-hærdning (`sort --compress-program`, `tree -o`, `uniq in out`) samt opdatering af to forældede Task 084-assertions i `policy_engine_test.rs` jf. AC2.

---

## 🧪 Verifikation (RED Test-hypoteser)
1. `hook antigravity` med `Task: NONE` på `run_command`:
   - **Skal godkendes (exit 0):** `find src -name '*.rs' -type f`, `wc -l Cargo.toml`, `git ls-files src/`, `xgauntlet --version`, `find src -name '*.rs' | sort | head -n 20`.
   - **Skal afvises (exit 1):** `find src -delete`, `find src -exec rm {} +`, `sort -o out.txt in.txt`, `git ls-files > out.txt`, `ls && rm foo`, `python3 -c "print(1)"`, `find src | xargs wc -l`.
2. Fejlbesked-assertion: Afvist `python3 -c "..."` under `Task: NONE` nævner konkret `python3` og angiver tilladte read-only alternativer uden at henvise til `CONTEXT.md` task scope eller `remote push`.

### Verifikationskommandoer
- `cargo run -p xgauntlet-cli -- check-spec -t 104`
- `cargo test -p gauntlet-policy-engine`
- `cargo test -p xgauntlet-core --test task_104_read_only_policy_test`
- `cargo test -p xgauntlet-core --test policy_engine_test`
- `cargo test -p xgauntlet-core --test hook_policy_and_telemetry_test`
- `cargo run -p xgauntlet-cli -- verify`

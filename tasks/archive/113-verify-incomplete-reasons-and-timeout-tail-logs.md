---
type: Task Package
title: "Task 113: Verify [INCOMPLETE]-årsager, Timeout/Failure Tail-Logs & Margin-Advarsel"
description: "Udskriv konkrete unresolved_criteria ved Verdict: [INCOMPLETE], stream stdout/stderr i gauntlet runner så timeouts og fejl viser de sidste ~25-30 linjer (samt valgfri logfilsti), vis gul margin-advarsel ved >=85% af timeout_seconds, og vis totalt antal konfigurerede lag i Invariants-tælleren."
status: done
intent: enhancement
feature: gauntlet
spec_ref: "specs/gauntlet.md"
generated: { by: process:antigravity-task-init, at: "2026-11-28T16:45:00Z" }
tags: [gauntlet, verify, dx, logging, telemetry]
scope:
  - "tasks/113-verify-incomplete-reasons-and-timeout-tail-logs.md"
  - "crates/xgauntlet-cli/src/handlers.rs"
  - "crates/xgauntlet-core/src/features/gauntlet/models.rs"
  - "crates/xgauntlet-core/src/features/gauntlet/runner.rs"
  - "crates/xgauntlet-core/src/features/gauntlet/pipeline.rs"
  - "crates/xgauntlet-core/src/features/tasks/cockpit.rs"
  - "specs/gauntlet.md"
  - "specs/telemetry.md"
  - "spec.md"
test_refs:
  - "crates/xgauntlet-core/tests/gauntlet_runner_test.rs"
  - "crates/xgauntlet-core/tests/cockpit_hud_truthfulness_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
---

# Task 113: Verify `[INCOMPLETE]`-årsager, Timeout/Failure Tail-Logs & Margin-Advarsel

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-28`

---

## 🎯 Formål

Fjern blinde fejl- og timeout-kørsler i `xgauntlet verify` samt upræcis lag-tæller i HUD:
1. Udskriv de konkrete `unresolved_criteria` i stdout ved `Verdict: [INCOMPLETE]` (og en tidlig advarsel før tunge testlag køres).
2. Bevar streamet stdout/stderr i `crates/xgauntlet-core/src/features/gauntlet/runner.rs`, også når et lag rammer `timeout_seconds` (`exit 124`), og udskriv de sidste ~25–30 linjer ved `[FAILED]` eller timeout (samt evt. sti til gemt logfil under `.xgauntlet/logs/`).
3. Vis en gul margin-advarsel, når et bestået lag bruger `>= 85 %` af sit konfigurerede `timeout_seconds`.
4. Vis antal konfigurerede lag fra `gauntlet.toml` som nævner i `Invariants: X/Y` ved afbrudt gauntlet i stedet for kun antal kørte checks.

---

## 📋 Acceptance Criteria

- [x] **AC1 (`[INCOMPLETE]` årsagsudskrift):** `render_verify_summary` i `crates/xgauntlet-cli/src/handlers.rs` udskriver alle `unresolved_criteria` direkte i stdout, når `verdict == "INCOMPLETE"` (og udsteder en tidlig advarsel, hvis aktive kriterier stadig står som `- [ ]`).
- [x] **AC2 (Streaming capture & hale-log ved fejl/timeout):** `runner.rs` fanger løbende stdout/stderr fra barneprocessen før timeout-kill, så både `[FAILED]` og `exit 124` timeout bevarer delvis output, skriver logfil under `.xgauntlet/logs/` og printer de sidste ~25–30 linjer + logfilsti i CLI-output.
- [x] **AC3 (Timeout-margin advarsel >85 %):** Når `duration_seconds >= timeout_seconds * 0.85`, vises en tydelig gul advarsel ved laget i `xgauntlet verify`.
- [x] **AC4 (Korrekt nævner i `Invariants: X/Y`):** Ved delvis/afbrudt verifikation beregnes nævneren ud fra de konfigurerede lag i `gauntlet.toml` fremfor kun længden af udførte `checks`.

---

## 🚫 Must NOT

- Må **IKKE** lade delvis bufferet stdout/stderr blokere barneprocessens pipes (deadlock på fuld OS pipe-buffer).
- Må **IKKE** gemme ukontrollerede gigabyte-logs i git-trackede filer (`.xgauntlet/logs/` skal forblive ignoreret).
- Må **IKKE** foretage remote publication (`git push`) eller destruktive git-kommandoer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-28: Oprettet draft-opgavepakke for `verify` diagnostics, timeout tail-logs og timeout-margin advarsler.
- 2026-11-28: Aktiveret Task 113, udvidet scope/test_refs til cockpit.rs, gauntlet/models.rs og cockpit_hud_truthfulness_test.rs efter Gate 1-godkendelse.
- 2026-11-28: Verificeret gennem fuld gauntlet og forseglet som DONE efter Gate 2-godkendelse.

---

## 🧪 Verifikation

- `cargo test -p xgauntlet-core --test gauntlet_runner_test`
- `cargo run -p xgauntlet-cli -- verify --task 113 --save`

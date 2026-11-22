---
type: Task Package
title: "Task 107: Unpinned Plugin Hook Paths & Extended Doctor Drift Diagnostics"
description: "Undgå version-pinnede ~/.cache/xgauntlet/vX.Y.Z/-stier i plugin install (hooks.json), og udvid xgauntlet doctor til at opdage global plugin version-drift, dobbelt-hooks mellem .agents/hooks.json og global plugin, stale .xgauntlet/active_task samt forældet HUD-skabelon i .agents/AGENTS.md."
status: active
intent: enhancement
feature: doctor
spec_ref: "specs/doctor.md"
generated: { by: process:antigravity-task-init, at: "2026-11-22T15:40:00Z" }
tags: [plugin, doctor, hooks, diagnostics, hud, drift]
scope:
  - "tasks/107-plugin-unpinned-hooks-and-doctor-drift-diagnostics.md"
  - "specs/doctor.md"
  - "specs/plugin.md"
  - "spec.md"
  - "crates/xgauntlet-core/src/features/plugin/installer.rs"
  - "crates/xgauntlet-core/src/features/doctor/checks/harnesses.rs"
  - "crates/xgauntlet-core/src/features/doctor/checks/governance.rs"
test_refs:
  - "crates/xgauntlet-core/tests/task_107_plugin_and_doctor_drift_test.rs"
  - "crates/xgauntlet-core/tests/plugin_distribution_test.rs"
  - "crates/xgauntlet-core/tests/doctor_diagnostics_test.rs"
---

# Task 107: Unpinned Plugin Hook Paths & Extended Doctor Drift Diagnostics

**Status**: `ACTIVE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-22`

---

## 🎯 Formål

Eliminer stille version-drift og dobbelte hook-udførelser i brugerens lokale miljø:

1. **Undgå version-pinnede cache-stier i `plugin install` (`hooks.json`)**: `crates/xgauntlet-core/src/features/plugin/installer.rs` (`install_into_directory`) indlejrer i dag ubetinget `std::env::current_exe()` i global `hooks.json`. Når `xgauntlet` startes via Node-bootstrapperen (`packages/cli/bin/xgauntlet.js`), peger `current_exe()` på en version-pinnet cache-sti (`~/.cache/xgauntlet/vX.Y.Z/xgauntlet`, `$XDG_CACHE_HOME/xgauntlet/vX.Y.Z/xgauntlet` eller `%LOCALAPPDATA%\xgauntlet\vX.Y.Z\xgauntlet.exe`), hvilket fastfryser globale hooks til en forældet binær efter senere opgraderinger.
2. **Udvid `xgauntlet doctor` med drift- og hygiejne-tjek** (`checks/harnesses.rs` og `checks/governance.rs`):
   - **(a) Global plugin version-drift & pinnede cache-stier**: Opdag afvigelse mellem `version` i installeret global `plugin.json` og kørende `crate::VERSION`, samt version-pinnede cache-stier i global `hooks.json`.
   - **(b) Dobbelt-hooks mellem repo `.agents/hooks.json` og global plugin**: Pt. tjekkes kun `~/.gemini/settings.json`; udvid til også at advare, når både workspace-lokal `.agents/hooks.json` og den globale plugin-`hooks.json` aktivt registrerer xGauntlet-hooks.
   - **(c) Stale `.xgauntlet/active_task`**: Overflad `StaleTaskBinding` i `check_governance`, når `.xgauntlet/active_task` peger på en terminal eller manglende opgave.
   - **(d) Forældet lokal HUD-skabelon i `.agents/AGENTS.md`**: Advar, hvis repoets `.agents/AGENTS.md` indeholder en lokal HUD-skabelon uden `Session:`-feltet, så ældre repos (f.eks. `kant`) ikke tavst mister `Session:`-telemetri i agent-svar.

---

## 📋 Acceptance Criteria

- [x] **AC1 (Unpinned `hooks.json` i `plugin install`)**: `install_into_directory` i `crates/xgauntlet-core/src/features/plugin/installer.rs` registrerer aldrig en version-pinnet cache-sti (`~/.cache/xgauntlet/vX.Y.Z/...`, `$XDG_CACHE_HOME/xgauntlet/vX.Y.Z/...` eller `%LOCALAPPDATA%\xgauntlet\vX.Y.Z\...`) i global `hooks.json`, men anvender den stabile launcher-kommando (`xgauntlet hook antigravity` / `xgauntlet telemetry --format antigravity-hook`), medmindre en eksplicit ikke-cachet, stabil binærsti er påkrævet.
- [x] **AC2 (`doctor` — Global plugin version-drift & pinnede hook-stier)**: `check_harnesses` i `crates/xgauntlet-core/src/features/doctor/checks/harnesses.rs` sammenligner `version` i installeret global `plugin.json` mod `crate::VERSION` og inspicerer global `hooks.json` for version-pinnede cache-stier; ved afvigelse udstedes `DoctorCheckStatus::Warn` med handlingsorienteret remediation (`xgauntlet plugin install --force`).
- [x] **AC3 (`doctor` — Dobbelt-hooks mellem repo `.agents/hooks.json` og global plugin)**: `check_harnesses(workspace)` opdager når både workspace-lokal `.agents/hooks.json` og den globale plugin-`hooks.json` aktivt registrerer `xgauntlet hook`/`xgauntlet telemetry`, og udsteder `Warn` med klar vejledning om deduplikering.
- [x] **AC4 (`doctor` — Stale `.xgauntlet/active_task` & forældet lokal HUD-skabelon)**: `check_governance` i `crates/xgauntlet-core/src/features/doctor/checks/governance.rs` udsteder `Warn` med `StaleTaskBinding::warning_message()`, hvis `.xgauntlet/active_task` peger på en terminal eller manglende opgave, og udsteder `Warn`, hvis `.agents/AGENTS.md` indeholder en lokal HUD-skabelon (`Standard Response HUD Protocol` / `**Status**:` med `Phase:`/`Gauntlet:`) uden `Session:`-feltet (uden falsk positiv på slanke projektfiler uden duplikeret HUD-skabelon jf. Task 110).
- [x] **AC5 (Isolerede tests & Living Spec ved aktivering)**: Dedikerede tests i `crates/xgauntlet-core/tests/task_107_plugin_and_doctor_drift_test.rs` dækker AC1–AC4 med midlertidige HOME/workspace-fixtures uden at påvirke udviklerens globale `~/.gemini`-mappe; ved aktivering af opgaven oprettes/bindes relevant living feature spec jf. ADR 0013.

---

## 🚫 Must NOT

- Må **IKKE** udføre skrivninger eller sideeffekter under `xgauntlet doctor` uden `--fix` (Workspace Diagnostics forbliver side-effect-free).
- Må **IKKE** udløse falsk positiv HUD-advarsel i repos, hvis `.agents/AGENTS.md` kun rummer projekt-specifik kontekst uden lokal HUD-skabelon (kompatibilitet med Task 110).
- Må **IKKE** bryde `max_file_lines = 800` i `governance.rs`/`harnesses.rs`/`installer.rs` eller `max_test_file_lines = 1000`.
- Må **IKKE** udføre remote publication (`git push`) eller destruktive git-operationer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-22: Oprettet draft-opgavepakke for unpinned plugin hook-stier og udvidet `xgauntlet doctor` drift-diagnostik (inkl. forældet lokal HUD-skabelon uden `Session:`). Living feature spec bindes ved aktivering.
- 2026-11-22: Aktiveret som ACTIVE med OKF v0.2 living feature specs (specs/doctor.md og specs/plugin.md) jf. ADR 0013.
- 2026-11-22: Implementeret unpinned cache-sti filtrering i plugin installer samt udvidet doctor-diagnostik for plugin version-drift, pinnede cache-stier, dobbelt-hooks mod `.agents/hooks.json`, stale `.xgauntlet/active_task` og forældet lokal HUD-skabelon uden `Session:`.

---

## 🧪 Verifikation

- **RED Test-hypoteser**:
  1. `plugin install` simuleret fra en cache-sti (`.../xgauntlet/v0.16.3/xgauntlet`) skriver i dag den version-pinnede sti ind i `hooks.json` i stedet for `xgauntlet hook antigravity`.
  2. `run_doctor` mod et temp-workspace med forældet global `plugin.json`, dobbelt-registrerede hooks (`.agents/hooks.json` + global `hooks.json`), stale `.xgauntlet/active_task` og gammel HUD-skabelon uden `Session:` returnerer i dag `Healthy` uden advarsler for disse fire tilstande.
- `xgauntlet check-spec -t 107`
- `cargo test -p xgauntlet-core --test task_107_plugin_and_doctor_drift_test`
- `cargo test -p xgauntlet-core --test plugin_distribution_test`
- `cargo test -p xgauntlet-core --test doctor_diagnostics_test`
- `cargo run -p xgauntlet-cli -- verify`

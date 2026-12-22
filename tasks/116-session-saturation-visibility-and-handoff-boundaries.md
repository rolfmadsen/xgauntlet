---
type: Task Package
title: "Task 116: Session Saturation Visibility, Accurate Telemetry & Mid-Task Handoff Boundaries"
description: "Gøre session-mætning synlig for brugeren i Antigravity under lange tool-loops, kalibrere turn-/token-målingen mod alarmtræthed, rette cockpit freshness/OOS samt xgauntlet status, og indføre tilstandsbevidst mid-task pause-handoff samt skarpere handoff-grænser."
status: active
intent: enhancement
feature: telemetry
spec_ref: "specs/telemetry.md"
generated: { by: process:antigravity-task-init, at: "2026-11-28T21:47:00Z" }
tags: [telemetry, antigravity, handoff, session-health, pre-invocation, hud, cockpit, status, okf]
scope:
  - "tasks/116-session-saturation-visibility-and-handoff-boundaries.md"
  - "crates/xgauntlet-core/src/features/telemetry/**"
  - "crates/xgauntlet-core/src/features/tasks/cockpit.rs"
  - "crates/xgauntlet-core/src/features/adapters/antigravity/**"
  - "crates/xgauntlet-core/src/features/checkpoint/**"
  - "crates/xgauntlet-cli/src/**"
  - ".agents/plugins/xgauntlet/rules/AGENTS.md"
  - ".agents/plugins/xgauntlet/skills/tdd/SKILL.md"
  - ".agents/plugins/xgauntlet/skills/spec/SKILL.md"
  - "specs/telemetry.md"
  - "specs/adapters.md"
  - "specs/checkpoint.md"
  - "specs/tasks.md"
  - "CONTEXT.md"
  - "crates/xgauntlet-core/tests/session_saturation_handoff_test.rs"
  - "crates/xgauntlet-core/tests/antigravity_hooks_test.rs"
  - "crates/xgauntlet-core/tests/task_110_plugin_rules_bundle_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/session_saturation_handoff_test.rs"
  - "crates/xgauntlet-core/tests/antigravity_hooks_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
---

# Task 116: Session Saturation Visibility, Accurate Telemetry & Mid-Task Handoff Boundaries

**Status**: `ACTIVE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-28`

## 🎯 Formål
Løse de observerede UX-, telemetri- og governance-brister i Google Antigravity (dokumenteret i live-audit af Kant-sessionerne Tasks 209–214):
1. **Skæv måling & alarmtræthed:** `parse_transcript_snapshot` tæller hvert `PLANNER_RESPONSE`-tool-step som en `turn` og estimerer tokens fra rå tekst i stedet for faktisk prompt-kontekst (`input_tokens + cache_read_tokens`).
2. **Usynlig eskalering under lange tool-loops:** `PreInvocation` undertrykker `metadata.user_markdown` helt under `invocationNum > 1`, så overgang til `Saturated`/`Critical` aldrig ses tydeligt i UI.
3. **Støjende Cockpit-freshness & tynd `xgauntlet status`:** `tasks/cockpit.rs` rapporterer `STALE (dirty tree)` på `tasks/*.md` med uændret `task_digest` og flagger `tasks/*.md` drafts som `OOS`, mens `xgauntlet status` kun udskriver 2 linjer versionstekst.
4. **Manglende mid-task handoff & uklare direktiver:** `SessionHandoff::generate` hardcoder `TASK: DONE` / `FORSEGLET`, `hud.rs` giver passiv fodnote i stedet for stop-ved-taskgrænse direktiv, og skills/regler mangler eksplicitte noter om `BypassSandbox: true` ved `checkpoint`, automatisk `status: done`, og `production_sloc <= 400` / `fan-out <= 10`.

## 📋 Acceptance Criteria
- [x] **AC1 (Kalibreret transcript-parsing & `SessionHealth` uden alarmtræthed):** Udskil transcript-parsing til `telemetry/transcript.rs`; tæl reelle `USER_INPUT` bruger-turns (fallback til model-steps kun hvis 0 user-linjer) og læs eksakte `input_tokens + cache_read_tokens` fra seneste `PLANNER_RESPONSE` i JSONL (fallback til char-estimat inkl. tool-outputs); tilføj `SessionHealthStatus::Critical` (`🚨 Critical`) ved `estimated_tokens >= 300_000` mens eksisterende `from_turns`/`from_usage`-kontrakter (`<=10` Optimal, `11..=18` Aging, `>=19` / `>=120k` Saturated) bevares bagudkompatible.
- [x] **AC2 (Synlig engangs-eskalering under tool-loops i Antigravity `PreInvocation`):** Når `SessionHealthStatus` krydser op i `Saturated` eller `Critical` under et internt tool-loop (`invocationNum > 1`), udsender `PreInvocation` et kompakt 1-linjes inline `metadata.user_markdown`-varsel én gang pr. eskaleringstrin (uden at forstyrre Smart Kadence for almindelige tool-loops uden eskalering).
- [x] **AC3 (Sandfærdig Cockpit Freshness, OOS-hygiejne & brugbar `xgauntlet status`):** `tasks/cockpit.rs` rapporterer `VerificationFreshness::Pass` når de eneste ucommitterede filer ud over runtime/evidens er `tasks/*.md` med uændret `task_digest` i `verification-report.json` (men `STALE` hvis `tasks/*.md` ændres efter `verify` eller kodefiler er dirty), undtager `tasks/*.md` fra `dirty_out_of_scope` i `evaluate_scope_hygiene`, og `xgauntlet status` (med valgfri `--workspace` og `--json`) udskriver både engine/platform-linjer og kompakt cockpit-overblik (aktiv task/idle, fase, gauntlet, dirty/OOS, drafts).
- [x] **AC4 (Tilstandsbevidst `SessionHandoff` & skarpere `AGENTS.md`/`SKILL.md` direktiver):** `SessionHandoff::generate` inspicerer opgavens faktiske status og afkrydsede/resterende AC'er og udsender `⏸️ SESSION PAUSE & HANDOFF` med `TASK: PAUSED (mid-task)` for aktive opgaver vs. `🏁 SESSION HANDOFF` med `TASK: DONE` for afsluttede opgaver (med `git push origin <branch>` eksplicit mærket til manuel brugerkørsel); `hud.rs`, `AGENTS.md`, `tdd/SKILL.md` og `spec/SKILL.md` dokumenterer handoff-grænser ved `Saturated`/`Critical`, `BypassSandbox: true` på `checkpoint`, at `checkpoint --phase done` selv sætter `status: done` og printer handoff, undgåelse af redundant manuel `clippy`/`check-spec` før `verify`, samt `production_sloc <= 400` / `fan-out <= 10`.
- [x] **AC5 (Verifikation & Living Specs):** Accepttests i `crates/xgauntlet-core/tests/session_saturation_handoff_test.rs` samt opdaterede `specs/telemetry.md`, `specs/adapters.md`, `specs/checkpoint.md` og `specs/tasks.md` består fuld `xgauntlet verify --task 116`.

## 🚫 Must NOT
- Må IKKE blokere kodeændrende tool-kald i `PreToolUse` baseret på `SessionHealth` (bevarer `specs/telemetry.md`-invarianten om strictly advisory `SessionHealth` og `<5ms` `PreToolUse`-latenstid).
- Må IKKE opfordre eller tvinge agenten til at afbryde midt i en ukompilerende/dirty `GREEN`-redigering; handoff skal ske ved rene task- eller del-checkpoint-grænser.
- Må IKKE introducere background daemons, eksterne netværkskald eller dyre repo-scans i `PreInvocation`-stien.
- Må IKKE spamme brugerens chat med fuld Start-HUD på hvert internt tool-kald (`invocationNum > 1`); kun målrettet engangs-eskalering ved tærskelovergang.
- Må IKKE bryde eksisterende kontrakter i `session_health_telemetry_test.rs`, `cockpit_hud_truthfulness_test.rs` eller `handoff_and_release_test.rs`.

## 📝 Revisions
- 2026-11-28: Oprettet som `DRAFT`-opgavepakke på baggrund af live-observation i Antigravity (214 turns / ~218k tok, 4 tasks i én session) og kodegennemgang af `telemetry.rs`, `hud.rs`, `jit.rs`, `session.rs` og `checkpoint/models.rs`.
- 2026-12-22: Aktiveret som `ACTIVE`, afklaret alle designbeslutninger, udvidet med cockpit freshness/OOS-fix samt brugbar `xgauntlet status` og skærpede `AGENTS.md`/`SKILL.md`-direktiver.

## 🧪 Verifikation
- `cargo run -p xgauntlet-cli -- check-spec -t 116 --context`
- `cargo test -p xgauntlet-core --test session_saturation_handoff_test --test session_health_telemetry_test --test cockpit_hud_truthfulness_test --test handoff_and_release_test`
- `cargo test -p xgauntlet-cli --test cli_args_test`
- `cargo run -p xgauntlet-cli -- verify --task 116`

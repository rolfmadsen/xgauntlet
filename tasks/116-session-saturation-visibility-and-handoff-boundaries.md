---
type: Task Package
title: "Task 116: Session Saturation Visibility, Accurate Telemetry & Mid-Task Handoff Boundaries"
description: "Gøre session-mætning synlig for brugeren i Antigravity under lange tool-loops, kalibrere turn-/token-målingen mod alarmtræthed, indføre klare handoff-grænser mellem tasks og tilføje tilstandsbevidst mid-task pause-handoff."
status: draft
intent: enhancement
feature: telemetry
spec_ref: "specs/telemetry.md"
generated: { by: process:antigravity-task-init, at: "2026-11-28T21:47:00Z" }
tags: [telemetry, antigravity, handoff, session-health, pre-invocation, hud, okf]
scope:
  - "tasks/116-session-saturation-visibility-and-handoff-boundaries.md"
  - "crates/xgauntlet-core/src/features/telemetry/**"
  - "crates/xgauntlet-core/src/features/adapters/antigravity/**"
  - "crates/xgauntlet-core/src/features/checkpoint/**"
  - "crates/xgauntlet-cli/src/**"
  - ".agents/plugins/xgauntlet/rules/AGENTS.md"
  - ".agents/plugins/xgauntlet/skills/tdd/SKILL.md"
  - ".agents/plugins/xgauntlet/hooks.json"
  - "specs/telemetry.md"
  - "specs/adapters.md"
  - "specs/checkpoint.md"
  - "CONTEXT.md"
  - "crates/xgauntlet-core/tests/session_saturation_handoff_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/session_saturation_handoff_test.rs"
---

# Task 116: Session Saturation Visibility, Accurate Telemetry & Mid-Task Handoff Boundaries

**Status**: `DRAFT`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-28`

## 🎯 Formål
Løse en observeret UX- og governance-brist i Google Antigravity, hvor `PreInvocation`-advarslen om mættet session (`🔴 Saturated • Forbered Handoff`) i praksis ignoreres af både bruger og LLM:

1. **Usynlig i UI under lange tool-loops:** I `crates/xgauntlet-core/src/features/adapters/antigravity/telemetry.rs` undertrykkes `metadata.user_markdown` helt når `invocationNum > 1`, så `PreInvocation`-advarslen gemmes som en sammenklappet teknisk *"Hook Json PreInvocation"*-linje inde i aktivitets-/thinking-sporet.
2. **Direktiv-kollision mod LLM'en:** I `hud.rs` / `jit.rs` injiceres en passiv fodnote (*"💡 Anbefaling: Sessionen nærmer sig mætning..."*) direkte under et hårdt imperativt TDD-direktiv (*"Execute autonomous TDD... Auto-transition immediately"*), uden regler for at stoppe ved opgave- eller del-checkpoint-grænser (f.eks. når en agent planlægger 3–4 tasks i streg i samme session).
3. **Skæv måling & alarmtræthed:** `parse_transcript_snapshot` i `session.rs` tæller hvert `PLANNER_RESPONSE`-tool-step som en `turn` (så `turns > 18` udløser `🔴 Saturated` alt for tidligt), medregner ikke tool-outputs i token-estimatet, og mangler eskaleringstrin over første `Saturated`-tærskel (f.eks. ved 200+ steps / >200k tokens).
4. **Manglende mid-task handoff:** `SessionHandoff::generate` i `checkpoint/models.rs` hardcoder `TASK: DONE` og `FORSEGLET`, så agenten ikke har en sandfærdig mekanisme til at pause og overdrage en stor opgave (eller et rent del-checkpoint) til en frisk session.

## 📋 Acceptance Criteria
- [ ] **AC1 (Synlig bruger-eskalering under tool-loops):** Når `SessionHealthStatus` krydser en kritisk tærskel (`Saturated` / `Critical`) under et autonomt tool-loop (`invocationNum > 1`), udsender `PreInvocation` et kort, tydeligt inline `metadata.user_markdown`-varsel én gang pr. eskaleringstrin (uden at genindføre HUD-spam på hvert tool-kald).
- [ ] **AC2 (Kalibreret session-telemetri uden alarmtræthed):** `parse_transcript_snapshot` og `SessionHealthStatus::from_usage` i `telemetry/session.rs` adskiller bruger-prompts (`USER_INPUT`) fra model-/tool-steps (`PLANNER_RESPONSE`), reflekterer realistisk kontekstbelastning (inkl. tool-outputs/størrelsesestimat) og introducerer et tydeligt eskaleringstrin (f.eks. `Critical`) ved reel høj mætning, så `structural_hud_fingerprint` fanger forværring.
- [ ] **AC3 (Klar handoff-prioritering ved naturlige grænser):** `hud.rs`, `jit.rs`, `.agents/plugins/xgauntlet/rules/AGENTS.md` og `tdd/SKILL.md` fjerner direktiv-kollisionen ved mætning: når sessionen er `Saturated`/`Critical`, må agenten ikke påbegynde næste task i planen, og i store multi-del-opgaver instrueres den i at afslutte igangværende atomiske grønne del-checkpoint og aflevere sessionen rent til brugeren.
- [ ] **AC4 (Tilstandsbevidst `xgauntlet handoff` til både `DONE` og mid-task pause):** `SessionHandoff::generate` (og CLI `xgauntlet handoff`) inspicerer opgavens faktiske status/fase og afkrydsede vs. resterende acceptkriterier, så mid-task handoff genererer et sandfærdigt `⏸️ SESSION PAUSE & HANDOFF`-kort i stedet for at hardcode `TASK: DONE` / `FORSEGLET`.
- [ ] **AC5 (Verifikation & Spec-paritet):** Dedikerede accepttests i `crates/xgauntlet-core/tests/session_saturation_handoff_test.rs` samt opdaterede feature-specs (`specs/telemetry.md`, `specs/adapters.md`, `specs/checkpoint.md`) består `xgauntlet check-spec --context`, `xgauntlet check-architecture` og `cargo test --workspace`.

## 🔍 Åbne Designspørgsmål til Sparring (Discover/Spec)
- Skal de kalibrerede tærskler baseres primært på samlet estimeret token-størrelse (inkl. tool-outputs) + `user_turns`, eller skal `model_steps` have sin egen højere tærskel (f.eks. 60 / 120 steps)?
- Skal vi udnytte Antigravitys `Stop`- eller `PostInvocation`-hook i `.agents/plugins/xgauntlet/hooks.json` som supplement til `PreInvocation` `user_markdown` (f.eks. for at fremhæve handoff-opfordring når en tur slutter i `Critical`/`Saturated`)?
- Skal `xgauntlet handoff` autodetektere mid-task pause vs. `DONE` ud fra opgavens faktiske status, eller også tilbyde eksplicit `--pause` / `--note` flag?
- Bør opgavepakken splittes i to mindre tasks under `spec` (Del 1: Telemetri-kalibrering + synlig `PreInvocation` `user_markdown`, Del 2: Tilstandsbevidst mid-task `handoff` + `AGENTS.md`/`JIT`-grænseregler)?

## 🚫 Must NOT
- Må IKKE blokere kodeændrende tool-kald i `PreToolUse` baseret på `SessionHealth` (bevarer `specs/telemetry.md`-invarianten om strictly advisory `SessionHealth` og `<5ms` `PreToolUse`-latenstid).
- Må IKKE opfordre eller tvinge agenten til at afbryde midt i en ukompilerende/dirty `GREEN`-redigering; handoff skal ske ved rene task- eller del-checkpoint-grænser.
- Må IKKE introducere background daemons, eksterne netværkskald eller dyre repo-scans i `PreInvocation`-stien.
- Må IKKE spamme brugerens chat med fuld Start-HUD på hvert internt tool-kald (`invocationNum > 1`); kun målrettet engangs-eskalering ved tærskelovergang.

## 📝 Revisions
- 2026-11-28: Oprettet som `DRAFT`-opgavepakke på baggrund af live-observation i Antigravity (214 turns / ~218k tok, 4 tasks i én session) og kodegennemgang af `telemetry.rs`, `hud.rs`, `jit.rs`, `session.rs` og `checkpoint/models.rs`.

## 🧪 Verifikation
- `xgauntlet check-spec -t 116`
- `cargo test -p xgauntlet-core --test session_saturation_handoff_test`
- `cargo test -p xgauntlet-core --test session_health_telemetry_test`
- `cargo test -p xgauntlet-core --test cockpit_hud_truthfulness_test`
- `cargo run -p xgauntlet-cli -- verify --task 116`

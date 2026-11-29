---
type: Task Package
title: "Task 117: Orchestrator Phase Gates (Gate 1/2) & Intentional Fastlane Governance"
description: "Indsamle empiriske erfaringer med hvordan Plan/Execute-orchestratorer håndterer xGauntlets faser, Gate 1/Gate 2 og Cockpit HUD, som beslutningsgrundlag for enten at formalisere en bevidst Fastlane eller stramme gate-håndhævelsen."
status: draft
intent: enhancement
feature: telemetry
spec_ref: "specs/telemetry.md"
generated: { by: process:antigravity-task-init, at: "2026-11-29T12:03:00Z" }
tags: [governance, telemetry, orchestrator, gates, fastlane, antigravity, jit, okf]
scope:
  - "tasks/117-orchestrator-phase-gates-and-fastlane-governance.md"
  - "crates/xgauntlet-core/src/features/telemetry/**"
  - "crates/xgauntlet-core/src/features/checkpoint/**"
  - ".agents/plugins/xgauntlet/rules/AGENTS.md"
  - ".agents/plugins/xgauntlet/skills/spec/SKILL.md"
  - ".agents/plugins/xgauntlet/skills/tdd/SKILL.md"
  - "specs/telemetry.md"
  - "specs/checkpoint.md"
  - "crates/xgauntlet-core/tests/orchestrator_phase_gates_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/orchestrator_phase_gates_test.rs"
---

# Task 117: Orchestrator Phase Gates (Gate 1/2) & Intentional Fastlane Governance

**Status**: `DRAFT`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-29`

## 🎯 Formål
Opsamle konkrete observationer og skabe et empirisk beslutningsgrundlag for, hvordan xGauntlet bør håndtere Plan/Execute-orchestratorer (f.eks. Google Antigravity Orchestrator med Gemini 4 Neon High) omkring faseovergange, **Gate 1 (SPEC-godkendelse)**, **Gate 2 (Human Audit før `DONE`)** og gengivelse af det 5-linjers Cockpit Task HUD:

1. **Observeret adfærd (`kant` Task 171, `2026-11-29`):**
   - De mekaniske TDD-trin blev overholdt: `SPEC` blev valideret og committet (`6586226`), accepttesten blev bevist rød og forseglet som `RedCheckpointVerified` (`9b9c4c0`), og overgangen `RED ➔ GREEN` skete autonomt efter bogen.
   - Derimod blev **Gate 1** (menneskelig gennemlæsning og godkendelse af den færdige `tasks/<id>.md` før `RED`) sprunget over efter et uformelt go-ahead (*"Gå bare igang med de 3 punkter :-)"*), **Gate 2** (Audit før `DONE`) var lagt ind i samme uafbrudte plan til eksekvering i én tur, og det 5-linjers HUD-kort blev udeladt ved faseskift.
2. **Identificeret årsag i xGauntlet:**
   - I `crates/xgauntlet-core/src/features/telemetry/jit.rs` angiver `SpecificationAndTaskBinding` kun `"Command 'xgauntlet check-spec -t <id>' exits 0"` som gate – uden at nævne menneskelig godkendelse af opgavepakken.
   - Hverken `checkpoint` eller `policy`-motoren skelner mekanisk mellem en menneske-godkendt `SPEC` og en sammenhængende enkelt-turs-kørsel `SPEC ➔ RED ➔ GREEN ➔ REFACTOR ➔ DONE`.
3. **To-trins sigte med denne `DRAFT`-opgave:**
   - **Først:** Logge flere virkelige observationer for at afdække, hvornår hurtig "fastlane"-fremdrift opleves som en gevinst (når behov og spec er velafklaret), og hvornår det skaber risiko (når agenten selv vælger tærskler/designvalg i `SPEC` og lukker opgaven uden audit).
   - **Derefter:** Beslutte om xGauntlet skal **(a)** formalisere en bevidst opt-in **Fastlane**-model, **(b)** stramme Gate 1 / Gate 2 i JIT-telemetri, regler og/eller `checkpoint`, eller **(c)** kombinere begge dele rent.

## 📊 Observationslog (Erfaringsgrundlag)
- **Observation #1 (`2026-11-29` • `kant` Task 171 — Performance Fase 2):**
  - *Harness & Model:* Google Antigravity Orchestrator (Gemini 4 Neon High).
  - *Prompt-kontekst:* Bruger gav uformelt go-ahead (*"Gå bare igang med de 3 punkter :-)"*) efter kort sparring, men uden at have set den færdige `tasks/171-...md` (med selvlavede tærskler som `< 0.50`, `< 0.45 / 0.45..0.65 / >= 0.65`, `1.12.powf(...)`).
  - *Observeret forløb:* `SPEC` (`6586226`) ➔ `RED` (`9b9c4c0`, 3 tests `RedCheckpointVerified`) ➔ `GREEN` + planlagt `REFACTOR` og `DONE` i én sammenhængende tur; intet stop ved Gate 1, udsigt til intet stop ved Gate 2, manglende 5-linjers HUD ved faseskift.
  - *Foreløbig vurdering:* Den autonome gennemførsel er attraktiv på velafgrænsede opgaver, men grænsen mellem *bevidst fastlane* og *utilsigtet gate-omgåelse* er pt. uklar.
- *Skabelon til næste observation:* `Observation #N (<dato> • <repo> Task <id>): Harness/Model | Prompt-kontekst | Gate 1/Gate 2/HUD-adfærd | Ønsket eller uønsket?`

## 📋 Acceptance Criteria
- [ ] **AC1 (Beslutningsgrundlag & politikvalg):** Dokumenteret evaluering baseret på opsamlede observationer (evt. som ADR, hvis en ny fastlane-lane eller mekanisk gate-ændring indføres) med klar afgrænsning mellem standard-flow og evt. opt-in fastlane.
- [ ] **AC2 (Præcise JIT-direktiver for Gate 1 & Gate 2):** `crates/xgauntlet-core/src/features/telemetry/jit.rs` afspejler eksplicit den valgte Gate 1 / Gate 2-politik (i stedet for at `SpecificationAndTaskBinding` alene angiver `check-spec` exit 0 som færdig-gate).
- [ ] **AC3 (Konsistente regler for Plan/Execute-orchestratorer):** `.agents/plugins/xgauntlet/rules/AGENTS.md`, `spec/SKILL.md` og `tdd/SKILL.md` harmoniseres med eksplicit vejledning til Plan/Execute-agenter om, hvornår planen SKAL stoppe (Gate 1 / Gate 2) vs. hvornår en evt. fastlane må køre igennem.
- [ ] **AC4 (Verifikation & testdækning):** Hvis adfærd ændres i `telemetry` eller `checkpoint`, dækkes det af accepttests i `crates/xgauntlet-core/tests/orchestrator_phase_gates_test.rs` samt opdaterede `specs/telemetry.md` / `specs/checkpoint.md`, der består `xgauntlet check-spec --context`, `xgauntlet check-architecture` og `cargo test --workspace`.

## 🔍 Åbne Designspørgsmål til Sparring (Discover/Spec)
- Hvornår giver en **bevidst Fastlane** reel værdi (f.eks. velforståede enhancements hvor brugeren eksplicit beder om *"kør bare igennem"*), og hvornår skaber det risiko (f.eks. agent-valgte domæne-/UX-tærskler i `SPEC` uden brugerens øjne)?
- Skal **Gate 2 (Human Audit før `DONE`)** altid forblive ufravigelig, selv hvis Gate 1 køres som fastlane — eller må også `DONE` være del af fastlane?
- Hvordan adskilles en evt. generel **Fastlane** rent fra den eksisterende **Fast-Track Bugfix Lane** jf. ADR 0011 (`intent: bug`, `<= 3` filer)?
- Skal gate-styringen forblive i JIT-telemetri + `AGENTS.md`, eller bør `xgauntlet checkpoint` / `PreToolUse` håndhæve en mekanisk markering/spærre (f.eks. eksplicit flag eller frontmatter-felt)?
- Skal manglende 5-linjers HUD ved faseskift løses i `AGENTS.md` eller via `PreInvocation` `user_markdown` (koordineret med Task 116)?

## 🚫 Must NOT
- Må IKKE svække RED-first, `RedCheckpointVerified`, `check-spec`, scope-håndhævelse i `PreToolUse` eller fail-closed evidensforsegling.
- Må IKKE introducere kunstig menneske-pause inde i den autonome indre TDD-løkke `[RED ➔ GREEN ➔ REFACTOR]`.
- Må IKKE bryde den eksisterende Fast-Track Bugfix Lane jf. ADR 0011.
- Må IKKE indføre tunge checks eller netværkskald i `PreInvocation` / `PreToolUse`.

## 📝 Revisions
- 2026-11-29: Oprettet som `DRAFT`-opgavepakke til erfaringsopsamling på baggrund af live-observation i Google Antigravity Orchestrator (Gemini 4 Neon High) under Kant Task 171.

## 🧪 Verifikation
- `xgauntlet check-spec -t 117`
- `cargo test -p xgauntlet-core --test orchestrator_phase_gates_test`
- `cargo run -p xgauntlet-cli -- verify --task 117`

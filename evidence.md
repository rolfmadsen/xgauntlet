# Verification Report

**Task ID**: `116-session-saturation-visibility-and-handoff-boundaries`  
**Task Title**: Task 116: Session Saturation Visibility, Accurate Telemetry & Mid-Task Handoff Boundaries  
**Verdict**: `PARTIAL`  
**Execution Origin**: `LOCAL`  
**Source Manifest Digest**: `18f8418b90b526a7ff8e4a5e636dcc7d864794f8f1c8f987d8659a019114f3e7`  
**Timestamp**: `2026-12-22T09:49:27Z`  
**Head**: `04c99e8`  
**Commit**: `04c99e8`  

## Acceptance Criteria

- [x] **AC1 (Kalibreret transcript-parsing & `SessionHealth` uden alarmtræthed):** Udskil transcript-parsing til `telemetry/transcript.rs`; tæl reelle `USER_INPUT` bruger-turns (fallback til model-steps kun hvis 0 user-linjer) og læs eksakte `input_tokens + cache_read_tokens` fra seneste `PLANNER_RESPONSE` i JSONL (fallback til char-estimat inkl. tool-outputs); tilføj `SessionHealthStatus::Critical` (`🚨 Critical`) ved `estimated_tokens >= 300_000` mens eksisterende `from_turns`/`from_usage`-kontrakter (`<=10` Optimal, `11..=18` Aging, `>=19` / `>=120k` Saturated) bevares bagudkompatible.
- [x] **AC2 (Synlig engangs-eskalering under tool-loops i Antigravity `PreInvocation`):** Når `SessionHealthStatus` krydser op i `Saturated` eller `Critical` under et internt tool-loop (`invocationNum > 1`), udsender `PreInvocation` et kompakt 1-linjes inline `metadata.user_markdown`-varsel én gang pr. eskaleringstrin (uden at forstyrre Smart Kadence for almindelige tool-loops uden eskalering).
- [x] **AC3 (Sandfærdig Cockpit Freshness, OOS-hygiejne & brugbar `xgauntlet status`):** `tasks/cockpit.rs` rapporterer `VerificationFreshness::Pass` når de eneste ucommitterede filer ud over runtime/evidens er `tasks/*.md` med uændret `task_digest` i `verification-report.json` (men `STALE` hvis `tasks/*.md` ændres efter `verify` eller kodefiler er dirty), undtager `tasks/*.md` fra `dirty_out_of_scope` i `evaluate_scope_hygiene`, og `xgauntlet status` (med valgfri `--workspace` og `--json`) udskriver både engine/platform-linjer og kompakt cockpit-overblik (aktiv task/idle, fase, gauntlet, dirty/OOS, drafts).
- [x] **AC4 (Tilstandsbevidst `SessionHandoff` & skarpere `AGENTS.md`/`SKILL.md` direktiver):** `SessionHandoff::generate` inspicerer opgavens faktiske status og afkrydsede/resterende AC'er og udsender `⏸️ SESSION PAUSE & HANDOFF` med `TASK: PAUSED (mid-task)` for aktive opgaver vs. `🏁 SESSION HANDOFF` med `TASK: DONE` for afsluttede opgaver (med `git push origin <branch>` eksplicit mærket til manuel brugerkørsel); `hud.rs`, `AGENTS.md`, `tdd/SKILL.md` og `spec/SKILL.md` dokumenterer handoff-grænser ved `Saturated`/`Critical`, `BypassSandbox: true` på `checkpoint`, at `checkpoint --phase done` selv sætter `status: done` og printer handoff, undgåelse af redundant manuel `clippy`/`check-spec` før `verify`, samt `production_sloc <= 400` / `fan-out <= 10`.
- [x] **AC5 (Verifikation & Living Specs):** Accepttests i `crates/xgauntlet-core/tests/session_saturation_handoff_test.rs` samt opdaterede `specs/telemetry.md`, `specs/adapters.md`, `specs/checkpoint.md` og `specs/tasks.md` består fuld `xgauntlet verify --task 116`.

---

## Verification Checks

| Check Name | Status | Exit Code | Duration (s) |
|---|---|---|---|
| `architecture` | `PASSED` | `0` | `0.410s` |
| `format` | `PASSED` | `0` | `0.354s` |
| `lint` | `PASSED` | `0` | `0.348s` |
| `unit` | `PASSED` | `0` | `90.364s` |
| `npm` | `PASSED` | `0` | `1.269s` |
| `invariants` | `PASSED` | `0` | `0.113s` |
| `mutation-testing-gauntlet` | `FAILED` | `101` | `0.028s` |

---

### 📜 Multi-Session Audit Lineage

| Session | Rolle | Fase | Commit | Tidsstempel | Status |
|---|---|---|---|---|---|
| `sess-0e5ff17b` | `System Architect` | `SPEC` | `0e5ff17` | `2026-10-25T14:51:15Z` | `VALID` |
| `sess-589985b0` | `TDD Craftsman` | `RED` | `589985b` | `2026-10-25T15:00:27Z` | `VALID` |
| `sess-89220d3e` | `TDD Craftsman` | `GREEN` | `89220d3` | `2026-10-25T15:05:09Z` | `VALID` |
| `sess-0de064f4` | `TDD Craftsman` | `REFACTOR` | `0de064f` | `2026-10-25T15:06:38Z` | `VALID` |
| `sess-26bd5b99` | `Software Engineer` | `DONE` | `26bd5b9` | `2026-10-25T14:16:13Z` | `VALID` |
| `sess-4a8a2566` | `System Architect` | `SPEC` | `4a8a256` | `2026-10-25T14:43:26Z` | `VALID` |
| `sess-4a8a2566` | `TDD Craftsman` | `RED` | `c1b2b2d` | `2026-10-25T14:50:03Z` | `VALID` |
| `sess-7793d1b7` | `TDD Craftsman` | `GREEN` | `7793d1b` | `2026-10-25T15:08:20Z` | `VALID` |
| `sess-58ba84b2` | `TDD Craftsman` | `REFACTOR` | `58ba84b` | `2026-10-25T15:08:57Z` | `VALID` |
| `sess-cfddffd7` | `Software Engineer` | `DONE` | `cfddffd` | `2026-10-25T15:12:16Z` | `VALID` |
| `sess-59e83396` | `System Architect` | `SPEC` | `59e8339` | `2026-10-25T15:21:43Z` | `VALID` |
| `sess-e36bbb3c` | `TDD Craftsman` | `RED` | `e36bbb3` | `2026-10-25T15:22:47Z` | `VALID` |
| `sess-3f63030e` | `TDD Craftsman` | `GREEN` | `3f63030` | `2026-10-25T15:28:34Z` | `VALID` |
| `sess-21582552` | `TDD Craftsman` | `REFACTOR` | `2158255` | `2026-10-25T15:32:13Z` | `VALID` |
| `sess-a70236ba` | `Software Engineer` | `DONE` | `a70236b` | `2026-10-25T15:33:55Z` | `VALID` |
| `sess-f50fd4dc` | `Software Engineer` | `DONE` | `f50fd4d` | `2026-10-25T15:34:59Z` | `VALID` |
| `sess-1d7f44ec` | `TDD Craftsman` | `RED` | `1d7f44e` | `2026-10-25T16:01:02Z` | `VALID` |
| `sess-9dc6319c` | `TDD Craftsman` | `GREEN` | `9dc6319` | `2026-10-25T16:06:50Z` | `VALID` |
| `sess-2c9ed01a` | `TDD Craftsman` | `REFACTOR` | `2c9ed01` | `2026-10-25T16:07:41Z` | `VALID` |
| `sess-fc17224e` | `Software Engineer` | `DONE` | `fc17224` | `2026-10-25T16:10:58Z` | `VALID` |
| `sess-8050b79d` | `System Architect` | `SPEC` | `8050b79` | `2026-10-25T16:19:49Z` | `VALID` |
| `sess-67315fa5` | `TDD Craftsman` | `RED` | `67315fa` | `2026-10-25T16:21:56Z` | `VALID` |
| `sess-8c983637` | `TDD Craftsman` | `GREEN` | `8c98363` | `2026-10-25T16:27:56Z` | `VALID` |
| `sess-24ac25ac` | `TDD Craftsman` | `REFACTOR` | `24ac25a` | `2026-10-25T16:28:37Z` | `VALID` |
| `sess-1884ade7` | `Software Engineer` | `DONE` | `1884ade` | `2026-10-25T16:29:59Z` | `VALID` |
| `sess-05fd66fd` | `System Architect` | `SPEC` | `05fd66f` | `2026-10-25T16:41:15Z` | `VALID` |
| `sess-de771be3` | `TDD Craftsman` | `RED` | `de771be` | `2026-10-25T16:47:22Z` | `VALID` |
| `sess-0c135645` | `TDD Craftsman` | `GREEN` | `0c13564` | `2026-10-25T16:55:51Z` | `VALID` |
| `sess-fdbda2ae` | `TDD Craftsman` | `REFACTOR` | `fdbda2a` | `2026-10-25T16:59:02Z` | `VALID` |
| `sess-aa21fa7f` | `Software Engineer` | `DONE` | `aa21fa7` | `2026-10-25T17:01:29Z` | `VALID` |
| `sess-88b26411` | `TDD Craftsman` | `RED` | `88b2641` | `2026-10-25T17:19:44Z` | `VALID` |
| `sess-e40eb6c5` | `TDD Craftsman` | `GREEN` | `e40eb6c` | `2026-10-25T17:23:59Z` | `VALID` |
| `sess-2604f95e` | `TDD Craftsman` | `REFACTOR` | `2604f95` | `2026-10-25T17:24:43Z` | `VALID` |
| `sess-4ead69e2` | `Software Engineer` | `DONE` | `4ead69e` | `2026-10-25T17:26:10Z` | `VALID` |
| `sess-94e8a286` | `TDD Craftsman` | `RED` | `94e8a28` | `2026-10-25T19:19:28Z` | `VALID` |
| `sess-fc38f6bb` | `TDD Craftsman` | `GREEN` | `fc38f6b` | `2026-10-25T19:22:06Z` | `VALID` |
| `sess-499be1ee` | `TDD Craftsman` | `REFACTOR` | `499be1e` | `2026-10-25T19:22:38Z` | `VALID` |
| `sess-dc9e26a3` | `Software Engineer` | `DONE` | `dc9e26a` | `2026-10-25T19:26:06Z` | `VALID` |
| `sess-2f2e2454` | `TDD Craftsman` | `RED` | `2f2e245` | `2026-10-25T19:34:52Z` | `VALID` |
| `sess-30e4ad7d` | `TDD Craftsman` | `GREEN` | `30e4ad7` | `2026-10-25T19:41:18Z` | `VALID` |
| `sess-9e9ed74b` | `TDD Craftsman` | `REFACTOR` | `9e9ed74` | `2026-10-25T19:43:16Z` | `VALID` |
| `sess-a15bf0d4` | `Software Engineer` | `DONE` | `a15bf0d` | `2026-10-25T19:48:47Z` | `VALID` |
| `sess-df1eb13b` | `System Architect` | `SPEC` | `df1eb13` | `2026-10-25T20:20:29Z` | `VALID` |
| `sess-76ff794c` | `TDD Craftsman` | `RED` | `76ff794` | `2026-10-25T20:21:37Z` | `VALID` |
| `sess-009bffa7` | `TDD Craftsman` | `GREEN` | `009bffa` | `2026-10-25T20:25:55Z` | `VALID` |
| `sess-94ccfcec` | `TDD Craftsman` | `REFACTOR` | `94ccfce` | `2026-10-25T20:27:03Z` | `VALID` |
| `sess-d0428ec1` | `Software Engineer` | `DONE` | `d0428ec` | `2026-10-25T20:29:20Z` | `VALID` |
| `sess-cb8a691b` | `TDD Craftsman` | `RED` | `cb8a691` | `2026-11-01T13:43:34Z` | `VALID` |
| `sess-5b500d3d` | `TDD Craftsman` | `GREEN` | `5b500d3` | `2026-11-01T13:48:21Z` | `VALID` |
| `sess-29ad1a97` | `TDD Craftsman` | `REFACTOR` | `29ad1a9` | `2026-11-01T13:49:03Z` | `VALID` |
| `sess-4791d8dd` | `Software Engineer` | `DONE` | `4791d8d` | `2026-11-01T13:51:30Z` | `VALID` |
| `sess-13cff77e` | `TDD Craftsman` | `RED` | `13cff77` | `2026-11-01T21:26:55Z` | `VALID` |
| `sess-c88c37bf` | `TDD Craftsman` | `GREEN` | `c88c37b` | `2026-11-01T21:28:26Z` | `VALID` |
| `sess-e016e08d` | `TDD Craftsman` | `REFACTOR` | `e016e08` | `2026-11-01T21:30:52Z` | `VALID` |
| `sess-6830743a` | `TDD Craftsman` | `RED` | `6830743` | `2026-11-01T21:46:42Z` | `VALID` |
| `sess-f297ad6e` | `TDD Craftsman` | `GREEN` | `f297ad6` | `2026-11-01T21:51:23Z` | `VALID` |
| `sess-8417e79d` | `System Architect` | `SPEC` | `8417e79` | `2026-11-02T05:59:35Z` | `VALID` |
| `sess-058933a5` | `TDD Craftsman` | `RED` | `058933a` | `2026-11-02T06:02:57Z` | `VALID` |
| `sess-23386a2d` | `TDD Craftsman` | `GREEN` | `23386a2` | `2026-11-02T06:04:32Z` | `VALID` |
| `sess-e3fb756b` | `TDD Craftsman` | `REFACTOR` | `e3fb756` | `2026-11-02T06:05:37Z` | `VALID` |
| `sess-9630313f` | `Software Engineer` | `DONE` | `9630313` | `2026-11-02T06:16:21Z` | `VALID` |
| `sess-3c8efbb5` | `System Architect` | `SPEC` | `3c8efbb` | `2026-11-07T16:30:08Z` | `VALID` |
| `sess-c1b1ac18` | `TDD Craftsman` | `RED` | `c1b1ac1` | `2026-11-07T16:57:31Z` | `VALID` |
| `sess-e89a848e` | `TDD Craftsman` | `GREEN` | `e89a848` | `2026-11-07T17:10:39Z` | `VALID` |
| `sess-a99fddcc` | `TDD Craftsman` | `REFACTOR` | `a99fddc` | `2026-11-07T17:12:33Z` | `VALID` |
| `sess-04f946ba` | `Software Engineer` | `DONE` | `04f946b` | `2026-11-07T17:14:37Z` | `VALID` |
| `sess-9864551f` | `TDD Craftsman` | `RED` | `9864551` | `2026-11-07T20:27:43Z` | `VALID` |
| `sess-6392a887` | `TDD Craftsman` | `GREEN` | `6392a88` | `2026-11-07T20:30:02Z` | `VALID` |
| `sess-914e0f56` | `TDD Craftsman` | `REFACTOR` | `914e0f5` | `2026-11-07T20:30:43Z` | `VALID` |
| `sess-4e1140b4` | `Software Engineer` | `DONE` | `4e1140b` | `2026-11-07T20:34:42Z` | `VALID` |
| `sess-42338d07` | `TDD Craftsman` | `RED` | `42338d0` | `2026-11-07T21:07:20Z` | `VALID` |
| `sess-299280fb` | `TDD Craftsman` | `GREEN` | `299280f` | `2026-11-07T21:08:36Z` | `VALID` |
| `sess-14cf3261` | `TDD Craftsman` | `REFACTOR` | `14cf326` | `2026-11-07T21:08:46Z` | `VALID` |
| `sess-a9ab39e8` | `Software Engineer` | `DONE` | `a9ab39e` | `2026-11-07T21:10:12Z` | `VALID` |
| `sess-9c6a3dd8` | `TDD Craftsman` | `RED` | `9c6a3dd` | `2026-11-07T21:23:30Z` | `VALID` |
| `sess-369239dc` | `TDD Craftsman` | `GREEN` | `369239d` | `2026-11-07T21:24:12Z` | `VALID` |
| `sess-b85f7aa0` | `TDD Craftsman` | `REFACTOR` | `b85f7aa` | `2026-11-07T21:24:17Z` | `VALID` |
| `sess-3e6c2d6c` | `Software Engineer` | `DONE` | `3e6c2d6` | `2026-11-07T21:25:40Z` | `VALID` |
| `sess-09d4cde5` | `System Architect` | `SPEC` | `09d4cde` | `2026-11-08T10:35:58Z` | `VALID` |
| `sess-83796de5` | `TDD Craftsman` | `RED` | `83796de` | `2026-11-08T10:38:43Z` | `VALID` |
| `sess-ee49883c` | `TDD Craftsman` | `GREEN` | `ee49883` | `2026-11-08T10:45:18Z` | `VALID` |
| `sess-b98d084b` | `TDD Craftsman` | `REFACTOR` | `b98d084` | `2026-11-08T10:46:28Z` | `VALID` |
| `sess-4a6f2417` | `Software Engineer` | `DONE` | `4a6f241` | `2026-11-08T10:54:42Z` | `VALID` |
| `sess-c66898cd` | `System Architect` | `SPEC` | `c66898c` | `2026-11-08T10:58:26Z` | `VALID` |
| `sess-2fbdfbf9` | `TDD Craftsman` | `RED` | `2fbdfbf` | `2026-11-08T10:58:40Z` | `VALID` |
| `sess-f1cc49de` | `TDD Craftsman` | `GREEN` | `f1cc49d` | `2026-11-08T10:59:08Z` | `VALID` |
| `sess-7b9886b9` | `TDD Craftsman` | `REFACTOR` | `7b9886b` | `2026-11-08T10:59:15Z` | `VALID` |
| `sess-7f935cb6` | `Software Engineer` | `DONE` | `7f935cb` | `2026-11-08T11:00:39Z` | `VALID` |
| `sess-bfa7d2a0` | `System Architect` | `SPEC` | `bfa7d2a` | `2026-11-08T11:07:53Z` | `VALID` |
| `sess-9cb0fc68` | `TDD Craftsman` | `RED` | `9cb0fc6` | `2026-11-08T11:08:23Z` | `VALID` |
| `sess-f91e9316` | `TDD Craftsman` | `GREEN` | `f91e931` | `2026-11-08T11:10:00Z` | `VALID` |
| `sess-ece68b5c` | `TDD Craftsman` | `REFACTOR` | `ece68b5` | `2026-11-08T11:10:17Z` | `VALID` |
| `sess-779fc9b4` | `Software Engineer` | `DONE` | `779fc9b` | `2026-11-08T11:12:05Z` | `VALID` |
| `sess-a3b59688` | `System Architect` | `SPEC` | `a3b5968` | `2026-11-08T11:22:04Z` | `VALID` |
| `sess-f5977393` | `TDD Craftsman` | `RED` | `f597739` | `2026-11-08T11:22:33Z` | `VALID` |
| `sess-39e55163` | `TDD Craftsman` | `GREEN` | `39e5516` | `2026-11-08T11:25:12Z` | `VALID` |
| `sess-5788ad0d` | `TDD Craftsman` | `REFACTOR` | `5788ad0` | `2026-11-08T11:25:24Z` | `VALID` |
| `sess-98f9a33f` | `Software Engineer` | `DONE` | `98f9a33` | `2026-11-08T11:29:39Z` | `VALID` |
| `sess-dc6456b7` | `System Architect` | `SPEC` | `dc6456b` | `2026-11-08T11:45:16Z` | `VALID` |
| `sess-805948b8` | `TDD Craftsman` | `RED` | `805948b` | `2026-11-08T11:45:47Z` | `VALID` |
| `sess-4f3d14c5` | `TDD Craftsman` | `GREEN` | `4f3d14c` | `2026-11-08T11:49:09Z` | `VALID` |
| `sess-8a7c7d00` | `TDD Craftsman` | `REFACTOR` | `8a7c7d0` | `2026-11-08T11:49:24Z` | `VALID` |
| `sess-75662c01` | `Software Engineer` | `DONE` | `75662c0` | `2026-11-08T11:51:59Z` | `VALID` |
| `sess-73ccd57c` | `System Architect` | `SPEC` | `73ccd57` | `2026-11-08T11:55:44Z` | `VALID` |
| `sess-b4e22626` | `TDD Craftsman` | `RED` | `b4e2262` | `2026-11-08T11:56:25Z` | `VALID` |
| `sess-1045ab7b` | `TDD Craftsman` | `GREEN` | `1045ab7` | `2026-11-08T11:57:32Z` | `VALID` |
| `sess-7a9bd92a` | `TDD Craftsman` | `REFACTOR` | `7a9bd92` | `2026-11-08T11:57:46Z` | `VALID` |
| `sess-6132745a` | `Software Engineer` | `DONE` | `6132745` | `2026-11-08T11:58:44Z` | `VALID` |
| `sess-ac4b1ae4` | `System Architect` | `SPEC` | `ac4b1ae` | `2026-11-08T12:00:08Z` | `VALID` |
| `sess-f06083ce` | `TDD Craftsman` | `RED` | `f06083c` | `2026-11-08T12:00:26Z` | `VALID` |
| `sess-09e1fde6` | `TDD Craftsman` | `GREEN` | `09e1fde` | `2026-11-08T12:01:28Z` | `VALID` |
| `sess-170f6508` | `TDD Craftsman` | `REFACTOR` | `170f650` | `2026-11-08T12:01:52Z` | `VALID` |
| `sess-42745d1f` | `Software Engineer` | `DONE` | `42745d1` | `2026-11-08T12:02:51Z` | `VALID` |
| `sess-5efbd3f5` | `System Architect` | `SPEC` | `5efbd3f` | `2026-11-08T13:55:22Z` | `VALID` |
| `sess-8abd7c6f` | `TDD Craftsman` | `RED` | `8abd7c6` | `2026-11-08T13:57:50Z` | `VALID` |
| `sess-7eb2d1cc` | `TDD Craftsman` | `GREEN` | `7eb2d1c` | `2026-11-08T14:09:17Z` | `VALID` |
| `sess-0cb16c60` | `Software Engineer` | `DONE` | `0cb16c6` | `2026-11-08T14:11:10Z` | `VALID` |
| `sess-b0b6b0b8` | `System Architect` | `SPEC` | `b0b6b0b` | `2026-11-08T14:18:25Z` | `VALID` |
| `sess-80829e9c` | `TDD Craftsman` | `RED` | `80829e9` | `2026-11-08T14:19:13Z` | `VALID` |
| `sess-328c0dfa` | `TDD Craftsman` | `GREEN` | `328c0df` | `2026-11-08T14:24:34Z` | `VALID` |
| `sess-d608942a` | `Software Engineer` | `DONE` | `d608942` | `2026-11-08T14:38:28Z` | `VALID` |
| `sess-ee1eb4d4` | `System Architect` | `SPEC` | `ee1eb4d` | `2026-11-08T18:50:05Z` | `VALID` |
| `sess-2de532b7` | `TDD Craftsman` | `RED` | `2de532b` | `2026-11-08T18:51:11Z` | `VALID` |
| `sess-756d2e9a` | `TDD Craftsman` | `GREEN` | `756d2e9` | `2026-11-08T18:57:19Z` | `VALID` |
| `sess-124272b5` | `TDD Craftsman` | `REFACTOR` | `124272b` | `2026-11-08T19:03:19Z` | `VALID` |
| `sess-75363747` | `Software Engineer` | `DONE` | `7536374` | `2026-11-08T19:03:52Z` | `VALID` |
| `sess-59701644` | `Software Engineer` | `DONE` | `5970164` | `2026-11-08T20:01:05Z` | `VALID` |
| `sess-a1b0ce20` | `System Architect` | `SPEC` | `a1b0ce2` | `2026-11-08T20:01:30Z` | `VALID` |
| `sess-b6e47a63` | `TDD Craftsman` | `RED` | `b6e47a6` | `2026-11-08T20:02:03Z` | `VALID` |
| `sess-dcf2a26a` | `TDD Craftsman` | `GREEN` | `dcf2a26` | `2026-11-08T20:03:23Z` | `VALID` |
| `sess-ac6470c3` | `TDD Craftsman` | `REFACTOR` | `ac6470c` | `2026-11-08T20:03:28Z` | `VALID` |
| `sess-1da042d4` | `Software Engineer` | `DONE` | `1da042d` | `2026-11-08T20:08:20Z` | `VALID` |
| `sess-9d4cae5f` | `System Architect` | `SPEC` | `9d4cae5` | `2026-11-08T20:24:47Z` | `VALID` |
| `sess-6c96f37f` | `TDD Craftsman` | `RED` | `6c96f37` | `2026-11-08T20:25:15Z` | `VALID` |
| `sess-1c88beb6` | `TDD Craftsman` | `GREEN` | `1c88beb` | `2026-11-08T20:26:01Z` | `VALID` |
| `sess-f12003e4` | `TDD Craftsman` | `REFACTOR` | `f12003e` | `2026-11-08T20:26:06Z` | `VALID` |
| `sess-94a410e0` | `Software Engineer` | `DONE` | `94a410e` | `2026-11-08T20:30:04Z` | `VALID` |
| `sess-104d6609` | `System Architect` | `SPEC` | `104d660` | `2026-11-08T20:39:54Z` | `VALID` |
| `sess-01629edd` | `TDD Craftsman` | `RED` | `01629ed` | `2026-11-08T20:40:17Z` | `VALID` |
| `sess-5190370e` | `Software Engineer` | `DONE` | `5190370` | `2026-11-08T20:57:01Z` | `VALID` |
| `sess-c76308a5` | `System Architect` | `SPEC` | `c76308a` | `2026-11-08T21:11:02Z` | `VALID` |
| `sess-4d30c2e7` | `TDD Craftsman` | `RED` | `4d30c2e` | `2026-11-08T21:15:10Z` | `VALID` |
| `sess-1207e241` | `TDD Craftsman` | `GREEN` | `1207e24` | `2026-11-08T21:22:40Z` | `VALID` |
| `sess-c1e6353a` | `TDD Craftsman` | `REFACTOR` | `c1e6353` | `2026-11-08T21:22:57Z` | `VALID` |
| `sess-09f569a3` | `Software Engineer` | `DONE` | `09f569a` | `2026-11-08T21:24:20Z` | `VALID` |
| `sess-0edf7cc0` | `System Architect` | `SPEC` | `0edf7cc` | `2026-11-08T21:27:06Z` | `VALID` |
| `sess-7b20cbd9` | `TDD Craftsman` | `RED` | `7b20cbd` | `2026-11-08T21:27:21Z` | `VALID` |
| `sess-ba5f3e27` | `TDD Craftsman` | `GREEN` | `ba5f3e2` | `2026-11-08T21:29:54Z` | `VALID` |
| `sess-3aa0594a` | `TDD Craftsman` | `REFACTOR` | `3aa0594` | `2026-11-08T21:29:57Z` | `VALID` |
| `sess-5dcfc29d` | `Software Engineer` | `DONE` | `5dcfc29` | `2026-11-08T21:31:29Z` | `VALID` |
| `sess-e1194359` | `System Architect` | `SPEC` | `e119435` | `2026-11-14T14:21:06Z` | `VALID` |
| `sess-3d875738` | `TDD Craftsman` | `RED` | `3d87573` | `2026-11-14T14:21:52Z` | `VALID` |
| `sess-b74d56c9` | `TDD Craftsman` | `GREEN` | `b74d56c` | `2026-11-14T14:23:40Z` | `VALID` |
| `sess-79221d85` | `TDD Craftsman` | `REFACTOR` | `79221d8` | `2026-11-14T14:24:15Z` | `VALID` |
| `sess-e6f903cd` | `Software Engineer` | `DONE` | `e6f903c` | `2026-11-14T14:27:33Z` | `VALID` |
| `sess-1788ce30` | `System Architect` | `SPEC` | `1788ce3` | `2026-11-14T15:10:17Z` | `VALID` |
| `sess-390a0cef` | `TDD Craftsman` | `RED` | `390a0ce` | `2026-11-14T15:11:15Z` | `VALID` |
| `sess-5289397d` | `TDD Craftsman` | `GREEN` | `5289397` | `2026-11-14T15:16:52Z` | `VALID` |
| `sess-f70899d2` | `TDD Craftsman` | `REFACTOR` | `f70899d` | `2026-11-14T15:17:32Z` | `VALID` |
| `sess-757b05c3` | `Software Engineer` | `DONE` | `757b05c` | `2026-11-14T15:19:16Z` | `VALID` |
| `sess-c8473f7f` | `System Architect` | `SPEC` | `c8473f7` | `2026-11-14T16:17:37Z` | `VALID` |
| `sess-2da5f7f8` | `TDD Craftsman` | `RED` | `2da5f7f` | `2026-11-14T16:18:19Z` | `VALID` |
| `sess-95e5c648` | `TDD Craftsman` | `GREEN` | `95e5c64` | `2026-11-14T16:20:48Z` | `VALID` |
| `sess-b30ef9f1` | `TDD Craftsman` | `REFACTOR` | `b30ef9f` | `2026-11-14T16:22:05Z` | `VALID` |
| `sess-5dbc5fd3` | `Software Engineer` | `DONE` | `5dbc5fd` | `2026-11-14T16:23:43Z` | `VALID` |
| `sess-563e349b` | `System Architect` | `SPEC` | `563e349` | `2026-11-14T16:29:36Z` | `VALID` |
| `sess-4a61ec1a` | `TDD Craftsman` | `RED` | `4a61ec1` | `2026-11-14T16:31:11Z` | `VALID` |
| `sess-d778103c` | `TDD Craftsman` | `GREEN` | `d778103` | `2026-11-14T16:38:52Z` | `VALID` |
| `sess-46c113f2` | `Software Engineer` | `DONE` | `46c113f` | `2026-11-14T16:43:00Z` | `VALID` |
| `sess-379d1ca2` | `System Architect` | `SPEC` | `379d1ca` | `2026-11-14T17:08:48Z` | `VALID` |
| `sess-488588b1` | `TDD Craftsman` | `RED` | `488588b` | `2026-11-14T17:10:10Z` | `VALID` |
| `sess-4b9095a9` | `TDD Craftsman` | `GREEN` | `4b9095a` | `2026-11-14T17:12:40Z` | `VALID` |
| `sess-084e5389` | `TDD Craftsman` | `REFACTOR` | `084e538` | `2026-11-14T17:15:50Z` | `VALID` |
| `sess-455298d0` | `Software Engineer` | `DONE` | `455298d` | `2026-11-14T17:17:33Z` | `VALID` |
| `sess-99fa2324` | `System Architect` | `SPEC` | `99fa232` | `2026-11-14T17:26:56Z` | `VALID` |
| `sess-f7a9ff41` | `TDD Craftsman` | `RED` | `f7a9ff4` | `2026-11-14T17:28:44Z` | `VALID` |
| `sess-9809ba43` | `TDD Craftsman` | `GREEN` | `9809ba4` | `2026-11-14T17:31:14Z` | `VALID` |
| `sess-d4caef32` | `TDD Craftsman` | `REFACTOR` | `d4caef3` | `2026-11-14T17:31:53Z` | `VALID` |
| `sess-843483c9` | `Software Engineer` | `DONE` | `843483c` | `2026-11-14T17:35:43Z` | `VALID` |
| `sess-c429cb45` | `System Architect` | `SPEC` | `c429cb4` | `2026-11-14T20:18:51Z` | `VALID` |
| `sess-f2e6e4df` | `TDD Craftsman` | `RED` | `f2e6e4d` | `2026-11-14T20:20:03Z` | `VALID` |
| `sess-460337d0` | `TDD Craftsman` | `GREEN` | `460337d` | `2026-11-14T20:23:03Z` | `VALID` |
| `sess-96382c65` | `Software Engineer` | `DONE` | `96382c6` | `2026-11-14T20:25:03Z` | `VALID` |
| `sess-1136e765` | `System Architect` | `SPEC` | `1136e76` | `2026-11-14T20:34:02Z` | `VALID` |
| `sess-4f3d952d` | `TDD Craftsman` | `RED` | `4f3d952` | `2026-11-14T20:34:36Z` | `VALID` |
| `sess-328ea217` | `TDD Craftsman` | `GREEN` | `328ea21` | `2026-11-14T20:35:47Z` | `VALID` |
| `sess-1b217c03` | `Software Engineer` | `DONE` | `1b217c0` | `2026-11-14T20:37:17Z` | `VALID` |
| `sess-771ea15d` | `TDD Craftsman` | `RED` | `771ea15` | `2026-11-14T20:49:27Z` | `VALID` |
| `sess-6162c02d` | `Software Engineer` | `DONE` | `6162c02` | `2026-11-14T20:51:24Z` | `VALID` |
| `sess-185a1649` | `System Architect` | `SPEC` | `185a164` | `2026-11-14T21:09:26Z` | `VALID` |
| `sess-d2fc06a1` | `TDD Craftsman` | `RED` | `d2fc06a` | `2026-11-14T21:11:35Z` | `VALID` |
| `sess-8a9e1d13` | `TDD Craftsman` | `GREEN` | `8a9e1d1` | `2026-11-14T21:19:18Z` | `VALID` |
| `sess-e63c1120` | `TDD Craftsman` | `REFACTOR` | `e63c112` | `2026-11-14T21:20:27Z` | `VALID` |
| `sess-6d3a1566` | `Software Engineer` | `DONE` | `6d3a156` | `2026-11-14T21:26:34Z` | `VALID` |
| `sess-6a8bdf81` | `System Architect` | `SPEC` | `6a8bdf8` | `2026-11-14T21:27:50Z` | `VALID` |
| `sess-b8fd9d44` | `TDD Craftsman` | `RED` | `b8fd9d4` | `2026-11-14T21:28:13Z` | `VALID` |
| `sess-6ae1d802` | `TDD Craftsman` | `GREEN` | `6ae1d80` | `2026-11-14T21:28:39Z` | `VALID` |
| `sess-6479ff91` | `Software Engineer` | `DONE` | `6479ff9` | `2026-11-14T21:31:45Z` | `VALID` |
| `sess-f5d94226` | `Software Engineer` | `DONE` | `f5d9422` | `2026-11-14T21:42:51Z` | `VALID` |
| `sess-bd492f28` | `System Architect` | `SPEC` | `bd492f2` | `2026-11-14T21:51:32Z` | `VALID` |
| `sess-d17ee4cc` | `TDD Craftsman` | `RED` | `d17ee4c` | `2026-11-14T21:52:26Z` | `VALID` |
| `sess-733f93da` | `TDD Craftsman` | `GREEN` | `733f93d` | `2026-11-14T21:56:16Z` | `VALID` |
| `sess-1e8e23b6` | `Software Engineer` | `DONE` | `1e8e23b` | `2026-11-14T21:57:20Z` | `VALID` |
| `sess-7e6721b9` | `System Architect` | `SPEC` | `7e6721b` | `2026-11-14T22:06:02Z` | `VALID` |
| `sess-395ba280` | `TDD Craftsman` | `RED` | `395ba28` | `2026-11-14T22:06:22Z` | `VALID` |
| `sess-c49fc87f` | `Software Engineer` | `DONE` | `c49fc87` | `2026-11-14T22:11:56Z` | `VALID` |
| `sess-1b5c6d9c` | `System Architect` | `SPEC` | `1b5c6d9` | `2026-11-15T11:38:23Z` | `VALID` |
| `sess-cd4dbc8d` | `TDD Craftsman` | `RED` | `cd4dbc8` | `2026-11-15T11:40:04Z` | `VALID` |
| `sess-3e65552f` | `TDD Craftsman` | `GREEN` | `3e65552` | `2026-11-15T11:47:40Z` | `VALID` |
| `sess-8ffbb73e` | `TDD Craftsman` | `REFACTOR` | `8ffbb73` | `2026-11-15T12:01:26Z` | `VALID` |
| `sess-fa1edabd` | `Software Engineer` | `DONE` | `fa1edab` | `2026-11-15T12:05:26Z` | `VALID` |
| `sess-1968aa50` | `System Architect` | `SPEC` | `1968aa5` | `2026-11-15T13:20:32Z` | `VALID` |
| `sess-47d4556a` | `TDD Craftsman` | `RED` | `47d4556` | `2026-11-15T13:22:25Z` | `VALID` |
| `sess-fdc85616` | `TDD Craftsman` | `GREEN` | `fdc8561` | `2026-11-15T13:33:41Z` | `VALID` |
| `sess-c014800a` | `TDD Craftsman` | `REFACTOR` | `c014800` | `2026-11-15T13:34:42Z` | `VALID` |
| `sess-2c694150` | `Software Engineer` | `DONE` | `2c69415` | `2026-11-15T13:42:27Z` | `VALID` |
| `sess-31f7f4fc` | `System Architect` | `SPEC` | `31f7f4f` | `2026-11-15T13:58:05Z` | `VALID` |
| `sess-8b8f2730` | `TDD Craftsman` | `RED` | `8b8f273` | `2026-11-15T13:59:37Z` | `VALID` |
| `sess-86a0204e` | `TDD Craftsman` | `GREEN` | `86a0204` | `2026-11-15T14:05:16Z` | `VALID` |
| `sess-1abd353d` | `TDD Craftsman` | `REFACTOR` | `1abd353` | `2026-11-15T14:06:34Z` | `VALID` |
| `sess-e7e8eada` | `Software Engineer` | `DONE` | `e7e8ead` | `2026-11-15T14:16:57Z` | `VALID` |
| `sess-dfa4e0d2` | `System Architect` | `SPEC` | `dfa4e0d` | `2026-11-15T14:31:10Z` | `VALID` |
| `sess-1373b73c` | `TDD Craftsman` | `RED` | `1373b73` | `2026-11-15T14:31:48Z` | `VALID` |
| `sess-fb279729` | `TDD Craftsman` | `GREEN` | `fb27972` | `2026-11-15T14:32:23Z` | `VALID` |
| `sess-59922502` | `Software Engineer` | `DONE` | `5992250` | `2026-11-15T14:35:05Z` | `VALID` |
| `sess-b0019aa3` | `System Architect` | `SPEC` | `b0019aa` | `2026-11-15T14:48:24Z` | `VALID` |
| `sess-0de5dbbf` | `TDD Craftsman` | `RED` | `0de5dbb` | `2026-11-15T14:48:52Z` | `VALID` |
| `sess-71e8b2da` | `TDD Craftsman` | `GREEN` | `71e8b2d` | `2026-11-15T14:53:42Z` | `VALID` |
| `sess-a2d1d120` | `Software Engineer` | `DONE` | `a2d1d12` | `2026-11-15T14:55:00Z` | `VALID` |
| `sess-9d0b4564` | `System Architect` | `SPEC` | `9d0b456` | `2026-11-15T15:05:16Z` | `VALID` |
| `sess-b34f8fd5` | `TDD Craftsman` | `RED` | `b34f8fd` | `2026-11-15T15:05:43Z` | `VALID` |
| `sess-6a721c4c` | `TDD Craftsman` | `GREEN` | `6a721c4` | `2026-11-15T15:06:18Z` | `VALID` |
| `sess-eb473070` | `Software Engineer` | `DONE` | `eb47307` | `2026-11-15T15:07:42Z` | `VALID` |
| `sess-74c671e6` | `System Architect` | `SPEC` | `74c671e` | `2026-11-15T15:08:10Z` | `VALID` |
| `sess-9cc144e4` | `TDD Craftsman` | `RED` | `9cc144e` | `2026-11-15T15:08:34Z` | `VALID` |
| `sess-60fda5fc` | `TDD Craftsman` | `GREEN` | `60fda5f` | `2026-11-15T15:10:24Z` | `VALID` |
| `sess-2e580fcd` | `Software Engineer` | `DONE` | `2e580fc` | `2026-11-15T15:11:39Z` | `VALID` |
| `sess-0890123e` | `System Architect` | `SPEC` | `0890123` | `2026-11-16T06:32:13Z` | `VALID` |
| `sess-84a7ff12` | `TDD Craftsman` | `RED` | `84a7ff1` | `2026-11-16T06:34:14Z` | `VALID` |
| `sess-ed03587c` | `TDD Craftsman` | `GREEN` | `ed03587` | `2026-11-16T06:37:26Z` | `VALID` |
| `sess-1aab8dea` | `TDD Craftsman` | `REFACTOR` | `1aab8de` | `2026-11-16T06:40:01Z` | `VALID` |
| `sess-5448f450` | `Software Engineer` | `DONE` | `5448f45` | `2026-11-16T06:42:14Z` | `VALID` |
| `sess-a313025c` | `System Architect` | `SPEC` | `a313025` | `2026-11-16T06:45:53Z` | `VALID` |
| `sess-4dac7092` | `TDD Craftsman` | `GREEN` | `4dac709` | `2026-11-16T06:54:46Z` | `VALID` |
| `sess-b7ff3986` | `Software Engineer` | `DONE` | `b7ff398` | `2026-11-16T06:56:02Z` | `VALID` |
| `sess-aa8d9683` | `TDD Craftsman` | `RED` | `aa8d968` | `2026-11-16T07:23:50Z` | `VALID` |
| `sess-1cae38bb` | `Software Engineer` | `DONE` | `1cae38b` | `2026-11-16T07:26:05Z` | `VALID` |
| `sess-73fe2778` | `System Architect` | `SPEC` | `73fe277` | `2026-11-21T15:22:47Z` | `VALID` |
| `sess-f0acef03` | `TDD Craftsman` | `RED` | `f0acef0` | `2026-11-21T15:24:54Z` | `VALID` |
| `sess-39ba95bc` | `TDD Craftsman` | `GREEN` | `39ba95b` | `2026-11-21T15:26:08Z` | `VALID` |
| `sess-a2078d12` | `Software Engineer` | `DONE` | `a2078d1` | `2026-11-21T15:30:30Z` | `VALID` |
| `sess-b5a1eee9` | `System Architect` | `SPEC` | `b5a1eee` | `2026-11-21T16:56:13Z` | `VALID` |
| `sess-11e89a0a` | `TDD Craftsman` | `RED` | `11e89a0` | `2026-11-21T16:57:41Z` | `VALID` |
| `sess-e3fea99c` | `TDD Craftsman` | `GREEN` | `e3fea99` | `2026-11-21T17:03:05Z` | `VALID` |
| `sess-65d657ed` | `Software Engineer` | `DONE` | `65d657e` | `2026-11-21T17:06:56Z` | `VALID` |
| `sess-d0ea67f1` | `System Architect` | `SPEC` | `d0ea67f` | `2026-11-21T17:22:24Z` | `VALID` |
| `sess-37221177` | `TDD Craftsman` | `RED` | `3722117` | `2026-11-21T17:23:04Z` | `VALID` |
| `sess-32be1d8c` | `TDD Craftsman` | `GREEN` | `32be1d8` | `2026-11-21T17:28:42Z` | `VALID` |
| `sess-1ce0e7c1` | `Software Engineer` | `DONE` | `1ce0e7c` | `2026-11-21T17:30:05Z` | `VALID` |
| `sess-6cfd29eb` | `TDD Craftsman` | `RED` | `6cfd29e` | `2026-11-22T15:53:23Z` | `VALID` |
| `sess-db632fa6` | `Software Engineer` | `DONE` | `db632fa` | `2026-11-22T15:56:34Z` | `VALID` |
| `sess-817c323e` | `System Architect` | `SPEC` | `817c323` | `2026-11-22T16:18:41Z` | `VALID` |
| `sess-b967db41` | `TDD Craftsman` | `RED` | `b967db4` | `2026-11-22T16:19:25Z` | `VALID` |
| `sess-9aeb06e7` | `TDD Craftsman` | `GREEN` | `9aeb06e` | `2026-11-22T16:59:50Z` | `VALID` |
| `sess-11133085` | `Software Engineer` | `DONE` | `1113308` | `2026-11-22T17:03:55Z` | `VALID` |
| `sess-f88cebec` | `System Architect` | `SPEC` | `f88cebe` | `2026-11-22T17:38:16Z` | `VALID` |
| `sess-1c477d85` | `TDD Craftsman` | `RED` | `1c477d8` | `2026-11-22T17:39:16Z` | `VALID` |
| `sess-8616fc04` | `TDD Craftsman` | `GREEN` | `8616fc0` | `2026-11-22T17:41:59Z` | `VALID` |
| `sess-7c22bad0` | `Software Engineer` | `DONE` | `7c22bad` | `2026-11-22T19:10:36Z` | `VALID` |
| `sess-84702066` | `System Architect` | `SPEC` | `8470206` | `2026-11-22T19:21:16Z` | `VALID` |
| `sess-88cdd059` | `TDD Craftsman` | `RED` | `88cdd05` | `2026-11-22T19:22:32Z` | `VALID` |
| `sess-15507cc4` | `TDD Craftsman` | `GREEN` | `15507cc` | `2026-11-22T19:25:08Z` | `VALID` |
| `sess-e4e8d95b` | `Software Engineer` | `DONE` | `e4e8d95` | `2026-11-22T19:29:14Z` | `VALID` |
| `sess-44adc031` | `System Architect` | `SPEC` | `44adc03` | `2026-11-22T19:36:54Z` | `VALID` |
| `sess-a1cc3a35` | `TDD Craftsman` | `RED` | `a1cc3a3` | `2026-11-22T19:37:39Z` | `VALID` |
| `sess-51aa15fd` | `TDD Craftsman` | `GREEN` | `51aa15f` | `2026-11-22T19:40:56Z` | `VALID` |
| `sess-d5e0705b` | `TDD Craftsman` | `REFACTOR` | `d5e0705` | `2026-11-22T19:41:15Z` | `VALID` |
| `sess-30c444a8` | `Software Engineer` | `DONE` | `30c444a` | `2026-11-22T19:46:36Z` | `VALID` |
| `sess-cf86125d` | `System Architect` | `SPEC` | `cf86125` | `2026-11-28T15:48:16Z` | `VALID` |
| `sess-d3c1dd02` | `TDD Craftsman` | `RED` | `d3c1dd0` | `2026-11-28T15:49:24Z` | `VALID` |
| `sess-19df4e37` | `TDD Craftsman` | `GREEN` | `19df4e3` | `2026-11-28T15:51:11Z` | `VALID` |
| `sess-da847aa8` | `Software Engineer` | `DONE` | `da847aa` | `2026-11-28T16:20:11Z` | `VALID` |
| `sess-991b7833` | `System Architect` | `SPEC` | `991b783` | `2026-11-28T16:32:34Z` | `VALID` |
| `sess-bbc62c67` | `TDD Craftsman` | `RED` | `bbc62c6` | `2026-11-28T16:33:11Z` | `VALID` |
| `sess-e02c9aaf` | `TDD Craftsman` | `GREEN` | `e02c9aa` | `2026-11-28T16:34:13Z` | `VALID` |
| `sess-bf84edfb` | `Software Engineer` | `DONE` | `bf84edf` | `2026-11-28T16:38:38Z` | `VALID` |
| `sess-634ea1c6` | `System Architect` | `SPEC` | `634ea1c` | `2026-11-28T16:47:13Z` | `VALID` |
| `sess-d360a578` | `TDD Craftsman` | `RED` | `d360a57` | `2026-11-28T16:48:00Z` | `VALID` |
| `sess-e1392bfd` | `TDD Craftsman` | `GREEN` | `e1392bf` | `2026-11-28T16:50:52Z` | `VALID` |
| `sess-4481a1f2` | `Software Engineer` | `DONE` | `4481a1f` | `2026-11-28T17:02:06Z` | `VALID` |
| `sess-96dea23b` | `System Architect` | `SPEC` | `96dea23` | `2026-11-28T17:20:53Z` | `VALID` |
| `sess-cf07f7c1` | `TDD Craftsman` | `RED` | `cf07f7c` | `2026-11-28T20:28:03Z` | `VALID` |
| `sess-1162db27` | `TDD Craftsman` | `GREEN` | `1162db2` | `2026-11-28T20:39:50Z` | `VALID` |
| `sess-71872030` | `Software Engineer` | `DONE` | `7187203` | `2026-11-28T20:44:28Z` | `VALID` |
| `sess-f96c01bc` | `System Architect` | `SPEC` | `f96c01b` | `2026-11-28T20:54:09Z` | `VALID` |
| `sess-0d9d6b70` | `TDD Craftsman` | `RED` | `0d9d6b7` | `2026-11-28T20:54:25Z` | `VALID` |
| `sess-9725c115` | `TDD Craftsman` | `GREEN` | `9725c11` | `2026-11-28T21:00:34Z` | `VALID` |
| `sess-59da02c5` | `Software Engineer` | `DONE` | `59da02c` | `2026-11-28T21:02:10Z` | `VALID` |
| `sess-c41b36df` | `System Architect` | `SPEC` | `c41b36d` | `2026-11-29T16:15:18Z` | `VALID` |
| `sess-aa50f3e8` | `TDD Craftsman` | `RED` | `aa50f3e` | `2026-11-29T16:16:38Z` | `VALID` |
| `sess-bfd5b775` | `TDD Craftsman` | `GREEN` | `bfd5b77` | `2026-11-29T16:19:53Z` | `VALID` |
| `sess-8588c59c` | `TDD Craftsman` | `REFACTOR` | `8588c59` | `2026-11-29T16:22:29Z` | `VALID` |
| `sess-dbd273b9` | `Software Engineer` | `DONE` | `dbd273b` | `2026-11-29T16:24:51Z` | `VALID` |
| `sess-1f7a3555` | `System Architect` | `SPEC` | `1f7a355` | `2026-11-29T16:29:18Z` | `VALID` |
| `sess-d5855d7d` | `TDD Craftsman` | `RED` | `d5855d7` | `2026-11-29T16:29:40Z` | `VALID` |
| `sess-9716a556` | `TDD Craftsman` | `GREEN` | `9716a55` | `2026-11-29T16:32:09Z` | `VALID` |
| `sess-a105e03a` | `Software Engineer` | `DONE` | `a105e03` | `2026-11-29T16:45:43Z` | `VALID` |
| `sess-c0d67872` | `System Architect` | `SPEC` | `c0d6787` | `2026-12-13T15:04:57Z` | `VALID` |
| `sess-496792b2` | `TDD Craftsman` | `RED` | `496792b` | `2026-12-13T15:05:19Z` | `VALID` |
| `sess-55eb9647` | `TDD Craftsman` | `GREEN` | `55eb964` | `2026-12-13T15:09:47Z` | `VALID` |
| `sess-7d81ca05` | `Software Engineer` | `DONE` | `7d81ca0` | `2026-12-13T15:11:41Z` | `VALID` |
| `sess-1a5be8c6` | `System Architect` | `SPEC` | `1a5be8c` | `2026-12-13T15:28:22Z` | `VALID` |
| `sess-0eb13097` | `TDD Craftsman` | `RED` | `0eb1309` | `2026-12-13T15:28:56Z` | `VALID` |
| `sess-90637367` | `TDD Craftsman` | `GREEN` | `9063736` | `2026-12-13T15:31:52Z` | `VALID` |
| `sess-7aa513c9` | `Software Engineer` | `DONE` | `7aa513c` | `2026-12-13T15:33:42Z` | `VALID` |
| `sess-480c54ca` | `System Architect` | `SPEC` | `480c54c` | `2026-12-13T15:46:53Z` | `VALID` |
| `sess-cdcaa104` | `TDD Craftsman` | `RED` | `cdcaa10` | `2026-12-13T15:47:28Z` | `VALID` |
| `sess-62bb926e` | `TDD Craftsman` | `GREEN` | `62bb926` | `2026-12-13T15:50:10Z` | `VALID` |
| `sess-d90bfba7` | `Software Engineer` | `DONE` | `d90bfba` | `2026-12-13T15:51:58Z` | `VALID` |
| `sess-384a1f78` | `System Architect` | `SPEC` | `384a1f7` | `2026-12-22T09:41:05Z` | `VALID` |
| `sess-244e55bc` | `TDD Craftsman` | `RED` | `244e55b` | `2026-12-22T09:41:41Z` | `VALID` |
| `sess-6713876f` | `TDD Craftsman` | `GREEN` | `6713876` | `2026-12-22T09:43:42Z` | `VALID` |
| `sess-e120afcd` | `TDD Craftsman` | `REFACTOR` | `e120afc` | `2026-12-22T09:45:27Z` | `VALID` |
| `sess-99fd2bcf` | `TDD Craftsman` | `REFACTOR` | `99fd2bc` | `2026-12-22T09:47:51Z` | `VALID` |
| `sess-04c99e86` | `Software Engineer` | `DONE` | `04c99e8` | `2026-12-22T09:49:39Z` | `VALID` |
| `sess-4cffac1b` | `System Architect` | `SPEC` | `4cffac1` | `2026-12-22T10:20:18Z` | `VALID` |
| `sess-3fb1fb72` | `TDD Craftsman` | `RED` | `3fb1fb7` | `2026-12-22T10:21:02Z` | `VALID` |

---

### 🧪 Test Provenance & Born-Green Verification

| Test Identifier | Status | Baseline Failure Digest | Verified At |
|---|---|---|---|
| `test_cli_task_id_alias_supported_on_verify` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_cli_task_id_alias_supported_on_check_spec` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_cli_task_id_alias_supported_on_handoff` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_cli_task_new_bugfix_one_liner_with_scope_and_test` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_verify_incomplete_prints_unresolved_criteria_and_early_warning` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_verify_failed_layer_prints_tail_lines_and_log_file_path` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_verify_timeout_margin_warning_at_85_percent` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_verify_respects_save_evidence_default_and_no_save_override` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_checkpoint_done_force_verify_flag_forces_rerun` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_check_architecture_renders_build_rs_notices_and_verify_warns_early` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_status_command_prints_compact_cockpit_snapshot` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_ac1_transcript_counts_user_turns_and_reads_exact_context_tokens_and_critical` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_ac2_pre_invocation_emits_one_shot_user_markdown_on_saturation_and_critical_escalation` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_ac3_cockpit_freshness_respects_verified_task_digest_and_exempts_draft_tasks_from_oos` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_ac4_state_aware_handoff_and_governance_directives` | `RedCheckpointVerified` | `33c79a1cf8bfad6b...` | `2026-12-22T10:41:41+01:00` |
| `test_concurrent_worktree_inverse_preflight_and_nonce_uniqueness` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_macos_style_symlinked_temp_and_workspace_parity` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_codebase_free_of_collision_prone_temp_paths_and_unix_only_env` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_no_unguarded_top_level_imports_in_platform_gated_tests` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_windows_cmd_invocations_do_not_embed_quoted_redirection` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_extract_declared_versions_includes_plugin_and_policy` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_update_manifest_versions_bumps_plugin_and_policy` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_18_3` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_npm_cli_readme_identical_to_root_readme` | `RedCheckpointVerified` | `5ab18c65ad75bcbb...` | `2026-12-13T16:47:28+01:00` |
| `test_parse_full_valid_gauntlet_toml` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_parse_valid_gauntlet_json` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_stack_profiles_registry_and_presets` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_detect_stack_from_workspace` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_validation_engine_catches_schema_defects` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_toml_rendering_and_roundtrip` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_load_config_from_workspace_file_or_fallback` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_malformed_syntax_errors` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_real_workspace_gauntlet_toml_passes_validation` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_stack_profiles_default_format_lint_types_optional` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_parse_toml_command_list_preserves_escaped_quotes_and_backslashes` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_18_2` | `RedCheckpointVerified` | `1e3b2fb781668f67...` | `2026-12-13T16:28:56+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_18_1` | `RedCheckpointVerified` | `ea3fd8fe8764fc29...` | `2026-12-13T16:05:19+01:00` |
| `AC1: release.yml enforces retention-days: 1 on SHA-pinned upload-artifact and includes cleanup-artifacts job` | `RedCheckpointVerified` | `ea3fd8fe8764fc29...` | `2026-12-13T16:05:19+01:00` |
| `AC3: ci.yml and release.yml use SHA-pinned Swatinem/rust-cache` | `RedCheckpointVerified` | `ea3fd8fe8764fc29...` | `2026-12-13T16:05:19+01:00` |
| `AC4: ci.yml restricts PR runs to Linux runners via valid strategy.matrix.os without matrix in job-level if` | `RedCheckpointVerified` | `ea3fd8fe8764fc29...` | `2026-12-13T16:05:19+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_18_0` | `RedCheckpointVerified` | `9f09a2a2f91d643f...` | `2026-11-29T17:29:40+01:00` |
| `test_ac1_done_reuses_passed_and_partial_without_reexecuting_pipeline` | `RedCheckpointVerified` | `3e0a04d0c2e9cb0d...` | `2026-11-29T17:16:38+01:00` |
| `test_ac1_done_rejects_reuse_on_source_task_config_partial_layer_or_invalid_report` | `RedCheckpointVerified` | `3e0a04d0c2e9cb0d...` | `2026-11-29T17:16:38+01:00` |
| `test_ac2_single_binary_harness_scoped_test_discovery_and_explicit_test_priority` | `RedCheckpointVerified` | `3e0a04d0c2e9cb0d...` | `2026-11-29T17:16:38+01:00` |
| `test_ac3_build_rs_guard_detects_unguarded_and_ignores_guarded_scripts` | `RedCheckpointVerified` | `3e0a04d0c2e9cb0d...` | `2026-11-29T17:16:38+01:00` |
| `test_ac4_diagnostic_parser_distinguishes_compile_timeout_from_hanging_test_timeout` | `RedCheckpointVerified` | `3e0a04d0c2e9cb0d...` | `2026-11-29T17:16:38+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_17_0` | `RedCheckpointVerified` | `7f2380adc915f258...` | `2026-11-28T21:54:25+01:00` |
| `test_rust_production_sloc_excludes_comments_and_inline_cfg_test` | `RedCheckpointVerified` | `539f1a201a73c867...` | `2026-11-28T21:28:03+01:00` |
| `test_polyglot_sloc_and_internal_fan_out_across_ts_py_go_java` | `RedCheckpointVerified` | `539f1a201a73c867...` | `2026-11-28T21:28:03+01:00` |
| `test_rust_internal_import_fan_out_normalizes_modules_and_triggers_gate` | `RedCheckpointVerified` | `539f1a201a73c867...` | `2026-11-28T21:28:03+01:00` |
| `test_composite_and_gate_prevents_false_positives_on_short_or_cohesive_files` | `RedCheckpointVerified` | `539f1a201a73c867...` | `2026-11-28T21:28:03+01:00` |
| `test_polyglot_lcom4_cohesion_clusters_detect_god_files_in_all_5_languages` | `RedCheckpointVerified` | `539f1a201a73c867...` | `2026-11-28T21:28:03+01:00` |
| `test_config_roundtrip_legacy_exemption_non_immunity_and_adr_0015_ratchets` | `RedCheckpointVerified` | `539f1a201a73c867...` | `2026-11-28T21:28:03+01:00` |
| `test_ac1_session_health_token_saturation_thresholds` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_ac1_pre_invocation_reads_per_session_health_from_conversation_id` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_ac1_truthful_verification_freshness_scope_hygiene_and_worktree` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_ac2_antigravity_system_message_user_markdown_smart_cadence` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_ac2_task_none_renders_read_only_banner_everywhere` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_ac3_render_box_card_and_agents_md_cadence_truthfulness` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_ac4_invariants_denominator_uses_configured_gauntlet_layers` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_streaming_capture_preserves_partial_output_and_writes_log_on_timeout` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_streaming_capture_does_not_deadlock_on_large_stdout_and_stderr` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_layer_result_records_configured_timeout_seconds` | `RedCheckpointVerified` | `dad3ef68fcc1acbf...` | `2026-11-28T17:48:00+01:00` |
| `test_ac1_mermaid_export_sorts_nodes_fields_variants_and_relations_deterministically` | `RedCheckpointVerified` | `c17e4053c7da5287...` | `2026-11-28T17:33:11+01:00` |
| `test_ac1_scan_workspace_topology_emits_deterministic_edges_and_mermaid` | `RedCheckpointVerified` | `c17e4053c7da5287...` | `2026-11-28T17:33:11+01:00` |
| `test_ac2_sync_workspace_diagrams_preserves_mtime_when_unchanged_and_updates_on_change` | `RedCheckpointVerified` | `c17e4053c7da5287...` | `2026-11-28T17:33:11+01:00` |
| `test_task_111_checkpoint_stdout_does_not_leak_raw_git_sha` | `RedCheckpointVerified` | `b930de56d0d706e0...` | `2026-11-28T16:49:24+01:00` |
| `test_antigravity_2_6_tools_normalization` | `RedCheckpointVerified` | `b930de56d0d706e0...` | `2026-11-28T16:49:24+01:00` |
| `test_antigravity_2_6_hook_handler_protocol` | `RedCheckpointVerified` | `b930de56d0d706e0...` | `2026-11-28T16:49:24+01:00` |
| `test_antigravity_resolve_effective_workspace_and_containment` | `RedCheckpointVerified` | `b930de56d0d706e0...` | `2026-11-28T16:49:24+01:00` |
| `test_antigravity_workspace_containment_denies_outside_repo` | `RedCheckpointVerified` | `b930de56d0d706e0...` | `2026-11-28T16:49:24+01:00` |
| `test_antigravity_exit_plan_mode_whitelist_and_fail_closed_other` | `RedCheckpointVerified` | `b930de56d0d706e0...` | `2026-11-28T16:49:24+01:00` |
| `test_antigravity_enter_plan_mode_whitelist_and_fail_closed_other` | `RedCheckpointVerified` | `b930de56d0d706e0...` | `2026-11-28T16:49:24+01:00` |
| `test_task_111_antigravity_ui_control_and_manage_task_kill_allowlist` | `RedCheckpointVerified` | `b930de56d0d706e0...` | `2026-11-28T16:49:24+01:00` |
| `test_ac1_embedded_rules_agents_md_content_and_antigravity_constraints` | `RedCheckpointVerified` | `db989727c6e454ca...` | `2026-11-22T20:37:39+01:00` |
| `test_ac2_plugin_install_writes_and_auto_syncs_rules_agents_md_respecting_dry_run` | `RedCheckpointVerified` | `db989727c6e454ca...` | `2026-11-22T20:37:39+01:00` |
| `test_ac2_antigravity_validate_plugin_validates_rules_directory` | `RedCheckpointVerified` | `db989727c6e454ca...` | `2026-11-22T20:37:39+01:00` |
| `test_ac3_scaffold_default_slim_vs_standalone_and_non_destructive` | `RedCheckpointVerified` | `db989727c6e454ca...` | `2026-11-22T20:37:39+01:00` |
| `test_ac3_cli_init_standalone_flag_and_repo_dogfooding` | `RedCheckpointVerified` | `db989727c6e454ca...` | `2026-11-22T20:37:39+01:00` |
| `test_ac1_ac2_multi_root_read_and_task_write_allowed_while_source_denied_under_task_none` | `RedCheckpointVerified` | `1852717a038c033e...` | `2026-11-22T20:22:32+01:00` |
| `test_ac2_secondary_repo_enforces_its_own_active_task_scope_without_cross_leakage` | `RedCheckpointVerified` | `1852717a038c033e...` | `2026-11-22T20:22:32+01:00` |
| `test_ac1_primary_worktree_priority_nested_roots_and_unconfigured_cwd_fallback` | `RedCheckpointVerified` | `1852717a038c033e...` | `2026-11-22T20:22:32+01:00` |
| `test_ac3_fail_closed_outside_paths_traversal_spoofing_symlinks_and_non_antigravity` | `RedCheckpointVerified` | `1852717a038c033e...` | `2026-11-22T20:22:32+01:00` |
| `test_ac1_human_only_task_bind_unbind_denied_with_4041` | `RedCheckpointVerified` | `04bac50d50da2248...` | `2026-11-22T18:39:16+01:00` |
| `test_ac1_direct_active_task_file_mutations_denied_with_4041` | `RedCheckpointVerified` | `04bac50d50da2248...` | `2026-11-22T18:39:16+01:00` |
| `test_ac1_adapter_hook_human_only_recovery_does_not_contradict_with_stale_binding` | `RedCheckpointVerified` | `04bac50d50da2248...` | `2026-11-22T18:39:16+01:00` |
| `test_ac2_read_only_task_list_and_status_remain_allowed` | `RedCheckpointVerified` | `04bac50d50da2248...` | `2026-11-22T18:39:16+01:00` |
| `test_ac3_primary_checkout_fallback_terminal_and_fail_closed_boundaries` | `RedCheckpointVerified` | `04bac50d50da2248...` | `2026-11-22T18:39:16+01:00` |
| `test_ac1_plugin_install_unpins_versioned_cache_paths` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_ac1_plugin_install_preserves_explicit_non_cached_stable_binary_path` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_ac2_doctor_warns_on_global_plugin_version_drift_and_pinned_hooks` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_ac2_doctor_no_drift_warning_when_plugin_matches_version_and_unpinned` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_ac3_doctor_warns_on_duplicate_workspace_and_global_plugin_hooks` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_ac3_doctor_no_duplicate_warning_when_workspace_hooks_disabled_or_absent` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_ac4_doctor_warns_on_stale_active_task_binding_done_and_missing` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_ac4_doctor_warns_on_outdated_local_hud_template_without_session` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_end_to_end_run_doctor_detects_all_four_drift_conditions_side_effect_free` | `RedCheckpointVerified` | `b4b2b2f5d60e403c...` | `2026-11-22T17:19:25+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_16_3` | `RedCheckpointVerified` | `4afb85f52ebae4a7...` | `2026-11-21T18:23:04+01:00` |
| `test_ac1_extended_read_only_allowlist_under_task_none` | `RedCheckpointVerified` | `32e5c9c16ff3a9f6...` | `2026-11-21T17:57:41+01:00` |
| `test_ac2_composable_pipelines_and_chains_under_task_none` | `RedCheckpointVerified` | `32e5c9c16ff3a9f6...` | `2026-11-21T17:57:41+01:00` |
| `test_ac3_actionable_reason_and_recovery_messages` | `RedCheckpointVerified` | `32e5c9c16ff3a9f6...` | `2026-11-21T17:57:41+01:00` |
| `test_ac4_tolerant_subagent_payload_parsing_and_diagnostics` | `RedCheckpointVerified` | `32e5c9c16ff3a9f6...` | `2026-11-21T17:57:41+01:00` |
| `test_cargo_toml_defines_size_optimized_release_profile` | `RedCheckpointVerified` | `99d9eb10c6327049...` | `2026-11-21T16:24:54+01:00` |
| `test_dependabot_groups_weekly_updates_by_ecosystem` | `RedCheckpointVerified` | `99d9eb10c6327049...` | `2026-11-21T16:24:54+01:00` |
| `AC4: ci.yml restricts PR runs to Linux runners while keeping 4-OS on main/tags` | `RedCheckpointVerified` | `99d9eb10c6327049...` | `2026-11-21T16:24:54+01:00` |
| `test_done_checkpoint_refreshes_evidence_digests_without_drift` | `RedCheckpointVerified` | `fe29378ad620b5af...` | `2026-11-16T08:23:50+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_16_2` | `RedCheckpointVerified` | `e74b5761be9dab92...` | `2026-11-16T07:47:04+01:00` |
| `test_models_and_conventions` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_compose_commit_message_variations` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_checkpoint_fails_without_active_task` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_spec_phase_checkpoint` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_red_phase_fails_when_test_passes` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_red_phase_succeeds_when_test_fails` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_autonomous_red_to_green_transition_checkpoint` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_green_phase_fails_when_test_fails` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_green_phase_succeeds_when_test_passes` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_refactor_phase_succeeds_when_green` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_skip_verify_override_bypasses_preflight` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_done_phase_succeeds_and_creates_chore_commit` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_cli_checkpoint_red_and_green_invariants` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_084_ac2_done_checkpoint_marks_task_done_and_commits` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_084_ac3_checkpoint_fails_fast_on_readonly_git_dir` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_084_ac4_red_preflight_allows_mixed_green_and_red_test_refs` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_085_ac2_xgauntlet_runtime_dir_gitignored_and_exempt_from_scope_check` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_100_ac1_done_checkpoint_auto_unbinds_matching_active_task` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_harness_whitelist_paths` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_session_brain_artifact_paths` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_windows_userprofile_and_cross_platform_path_normalization` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_backslash_traversal_rejected_across_platforms` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_hook_run_command_remains_strictly_gatekept` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_hook_parameters_outside_workspace_denied_with_path` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_structured_stderr_on_claude_code_and_malformed_stdin` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_hook_read_only_tools_allowed_in_spec_phase` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_rust_stack_profile_deduplication` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_hook_blocks_command_injection_and_unscoped_git_commit_without_task` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_100_hook_allows_unbind_and_warns_on_stale_binding` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_worktree_local_active_task_binding_overrides_highest_number` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_payload_worktree_resolution_across_all_four_harnesses` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_antigravity_and_claude_delegation_tools_enforced_by_policy` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_session_telemetry_isolated_per_session_id` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_100_ac2_stale_binding_diagnostics_and_recovery_hints` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_wasm_policy_engine_cold_start` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_read_operations_unrestricted` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_read_only_workspace_blocks_modifications` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_documentation_and_tasks_writable_without_active_task` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_production_code_write_requires_active_task` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_destructive_commands_strictly_denied` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_verification_and_inspection_commands_whitelisted` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_policy_engine_enforces_task_allowed_scopes_and_test_targets` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_destructive_git_command_evasions_and_wrappers_denied` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_empty_task_scope_fails_closed_on_code_and_repo_mutations` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_empty_scope_with_test_targets_strictly_isolates_test_files` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_084_ac1_readonly_inspection_and_chains_without_active_task` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_task_100_ac3_recovery_and_inspection_commands_allowed_without_active_task` | `RedCheckpointVerified` | `1e90fafc723d3019...` | `2026-11-16T07:34:14+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_16_1` | `RedCheckpointVerified` | `5622c8ceda5ccd95...` | `2026-11-15T16:08:34+01:00` |
| `test_ac5_cli_worktree_create_creates_in_repo_worktree_and_binds_task` | `RedCheckpointVerified` | `7bd7a75a3daf4993...` | `2026-11-15T16:05:43+01:00` |
| `test_ac5_cli_worktree_create_fails_closed_without_git_pollution_on_non_active_or_untracked_task` | `RedCheckpointVerified` | `7bd7a75a3daf4993...` | `2026-11-15T16:05:43+01:00` |
| `test_strip_windows_verbatim_prefix_normalizes_git_worktree_paths` | `RedCheckpointVerified` | `7bd7a75a3daf4993...` | `2026-11-15T16:05:43+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_16_0` | `RedCheckpointVerified` | `02061e3abe6c3d1b...` | `2026-11-15T15:48:52+01:00` |
| `test_ac1_feature_scoped_mermaid_includes_neighbors_and_excludes_unrelated_features` | `RedCheckpointVerified` | `f65110f9386ed29e...` | `2026-11-15T15:31:48+01:00` |
| `test_ac2_verify_save_syncs_architecture_md_and_feature_diagrams_without_tamper` | `RedCheckpointVerified` | `f65110f9386ed29e...` | `2026-11-15T15:31:48+01:00` |
| `test_ac3_pele_viewer_html_contains_pan_zoom_theme_tokens_and_offline_fallback` | `RedCheckpointVerified` | `f65110f9386ed29e...` | `2026-11-15T15:31:48+01:00` |
| `test_ac4_cockpit_hud_links_include_scoped_feature_diagram_or_architecture_md` | `RedCheckpointVerified` | `f65110f9386ed29e...` | `2026-11-15T15:31:48+01:00` |
| `test_task096_pele_playground_url_matches_empirical_share_links` | `RedCheckpointVerified` | `f65110f9386ed29e...` | `2026-11-15T15:31:48+01:00` |
| `test_cli_topology_export_with_feature_filter` | `RedCheckpointVerified` | `41cc2fbca888a0fa...` | `2026-11-15T14:59:37+01:00` |
| `test_cli_topology_open_no_browser_writes_pele_viewer_html` | `RedCheckpointVerified` | `41cc2fbca888a0fa...` | `2026-11-15T14:59:37+01:00` |
| `test_ac1_manifest_excludes_xgauntlet_and_worktrees` | `RedCheckpointVerified` | `d91924fd15ae68f6...` | `2026-11-15T12:40:04+01:00` |
| `test_ac1_checkpoint_stage_excludes_previously_tracked_xgauntlet` | `RedCheckpointVerified` | `d91924fd15ae68f6...` | `2026-11-15T12:40:04+01:00` |
| `test_ac2_checkpoint_done_leaves_clean_working_tree_when_evidence_tracked` | `RedCheckpointVerified` | `d91924fd15ae68f6...` | `2026-11-15T12:40:04+01:00` |
| `test_ac3_per_session_files_isolated_and_reset_preserves_other_tasks` | `RedCheckpointVerified` | `d91924fd15ae68f6...` | `2026-11-15T12:40:04+01:00` |
| `test_ac4_read_only_browser_and_custom_md_subagents_allowed_without_task` | `RedCheckpointVerified` | `d91924fd15ae68f6...` | `2026-11-15T12:40:04+01:00` |
| `test_ac4_workspace_branch_clone_resolved_safely` | `RedCheckpointVerified` | `d91924fd15ae68f6...` | `2026-11-15T12:40:04+01:00` |
| `test_ac4_allow_coordinated_inherit_opt_in_via_gauntlet_toml` | `RedCheckpointVerified` | `d91924fd15ae68f6...` | `2026-11-15T12:40:04+01:00` |
| `test_ac5_shared_cargo_target_dir_injected_in_linked_worktree` | `RedCheckpointVerified` | `d91924fd15ae68f6...` | `2026-11-15T12:40:04+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_15_1` | `RedCheckpointVerified` | `ba527e94e163d490...` | `2026-11-14T23:06:22+01:00` |
| `test_cli_check_attestation_help` | `RedCheckpointVerified` | `297134ee5038f8b5...` | `2026-11-14T22:52:26+01:00` |
| `test_cli_check_attestation_help_within_1mb_stack_limit` | `RedCheckpointVerified` | `297134ee5038f8b5...` | `2026-11-14T22:52:26+01:00` |
| `test_cli_check_attestation_fails_closed_on_missing_bundle` | `RedCheckpointVerified` | `297134ee5038f8b5...` | `2026-11-14T22:52:26+01:00` |
| `test_cli_check_attestation_succeeds_with_valid_bundle_and_json_output` | `RedCheckpointVerified` | `297134ee5038f8b5...` | `2026-11-14T22:52:26+01:00` |
| `test_cli_check_attestation_fails_closed_on_digest_mismatch` | `RedCheckpointVerified` | `297134ee5038f8b5...` | `2026-11-14T22:52:26+01:00` |
| `test_cli_check_attestation_fails_closed_on_repo_id_mismatch` | `RedCheckpointVerified` | `297134ee5038f8b5...` | `2026-11-14T22:52:26+01:00` |
| `test_cli_check_attestation_resolves_attestation_json_fallback_when_bundle_missing` | `RedCheckpointVerified` | `297134ee5038f8b5...` | `2026-11-14T22:52:26+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_15_0` | `RedCheckpointVerified` | `bae7992fc8b2e1e4...` | `2026-11-14T22:38:27+01:00` |
| `test_read_only_delegation_allowed_without_active_task` | `RedCheckpointVerified` | `661b6da179dff9b6...` | `2026-11-14T22:11:35+01:00` |
| `test_isolated_mutating_delegation_requires_active_task_and_allows_when_active` | `RedCheckpointVerified` | `661b6da179dff9b6...` | `2026-11-14T22:11:35+01:00` |
| `test_shared_inherit_mutating_delegation_denied_fail_closed` | `RedCheckpointVerified` | `661b6da179dff9b6...` | `2026-11-14T22:11:35+01:00` |
| `test_read_only_context_blocks_isolated_mutating_delegation` | `RedCheckpointVerified` | `661b6da179dff9b6...` | `2026-11-14T22:11:35+01:00` |
| `test_detect_next_task_number` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_slugify_and_formatting` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_scaffold_task_package_creates_valid_spec` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_scaffold_collision_fail_closed_without_force` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_parse_criteria_progress` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_git_telemetry_graceful_fallback` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_inspect_and_list_workspace_tasks` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_render_box_card_format_and_borders` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_render_box_card_progress_states` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_render_box_compact` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_render_box_card_long_strings_ellipsing_and_fixed_64_width` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_render_box_card_windows_path_normalization` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_recursive_task_discovery_and_global_id_increment` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_numeric_task_sorting_beyond_999_and_exact_prefix_priority` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_scaffold_in_subdir_and_archive_done_tasks_updates_spec_links` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_task_081_feature_frontmatter_and_legacy_slice_compatibility` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_task_087_archive_terminal_statuses_and_reject_non_terminal` | `RedCheckpointVerified` | `f1d6baab9f95ab4f...` | `2026-11-14T21:34:36+01:00` |
| `test_rust_target_resolver_standalone_integration_test` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_rust_target_resolver_harness_submodule` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_rust_target_resolver_lib_unit_test` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_rust_target_resolver_multi_crate_workspace` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_fast_track_eligibility_criteria` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_fast_track_done_without_red_commit_fails_closed` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_phase_machine_blocks_skipping_phases_for_non_fast_track` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_fast_track_two_step_red_to_done_pipeline` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_fixed_compute` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_small_bugfix_exempt_from_feature_spec_mapping` | `RedCheckpointVerified` | `f972267d04aab147...` | `2026-11-14T21:20:03+01:00` |
| `test_ac1_pre_invocation_schema_compliance_flat_format` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_ac1_pre_invocation_legacy_grouped_normalization` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_ac2_scaffold_hooks_fails_on_corrupt_json_without_clobbering` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_ac3_group_key_isolation_does_not_hijack_foreign_keys` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_ac4_scaffold_scenarios_comprehensive_suite` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_task_085_ac2_pre_invocation_records_session_and_pre_tool_use_does_not` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_task_085_ac2_pre_invocation_skips_session_recording_when_no_active_task` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_task_085_ac4_pre_invocation_snapshot_transcript_and_explicit_tokens` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_safe_non_destructive_guarantee_preserves_existing_files` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_force_flag_overwrites_existing_files` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_dry_run_does_not_modify_disk` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_stack_detection_and_custom_stacks` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_invalid_stack_rejected` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_generated_templates_pass_check_spec_and_config_validation` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_all_supported_stacks_generate_valid_configs` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_cli_init_integration` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_scaffold_agents_md_contains_dynamic_cockpit_hud_and_checkpoint_protocol` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_task_085_ac1_ac3_agents_md_start_end_hud_and_session_metric` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_session_health_status_transitions` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_token_estimation_deterministic` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_session_health_summary_formatting` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_session_tracker_persistence` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_task_telemetry_integration_and_rendering` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_task_085_ac2_ac3_hook_persists_session_for_inspect_and_blockquote_hud` | `RedCheckpointVerified` | `a34554b27e5c2116...` | `2026-11-14T18:28:44+01:00` |
| `test_ac1_architecture_config_toml_roundtrip_for_layers_slices_and_exemptions` | `RedCheckpointVerified` | `b458b0cc00ecfd26...` | `2026-11-14T17:31:11+01:00` |
| `test_ac2_gate_a_layer_direction_violations_across_rust_ts_and_java` | `RedCheckpointVerified` | `b458b0cc00ecfd26...` | `2026-11-14T17:31:11+01:00` |
| `test_ac2_gate_b_cross_slice_isolation_and_internal_slice_freedom` | `RedCheckpointVerified` | `b458b0cc00ecfd26...` | `2026-11-14T17:31:11+01:00` |
| `test_ac2_gate_c_clean_core_forbids_ui_framework_imports` | `RedCheckpointVerified` | `b458b0cc00ecfd26...` | `2026-11-14T17:31:11+01:00` |
| `test_ac3_domain_slice_task_spec_ref_validation_and_done_exemption` | `RedCheckpointVerified` | `b458b0cc00ecfd26...` | `2026-11-14T17:31:11+01:00` |
| `test_ac4_adr_lifecycle_statuses_and_release_coverage_filtering` | `RedCheckpointVerified` | `b458b0cc00ecfd26...` | `2026-11-14T17:31:11+01:00` |
| `test_ac5_sovereign_skills_and_coding_standards_document_slice_taxonomy_and_polyglot_examples` | `RedCheckpointVerified` | `b458b0cc00ecfd26...` | `2026-11-14T17:31:11+01:00` |
| `test_task_078_scope_aware_slice_mapping_and_two_way_traceability` | `RedCheckpointVerified` | `b458b0cc00ecfd26...` | `2026-11-14T17:31:11+01:00` |
| `test_manifest_version_extraction_and_harmony` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_manifest_version_mismatch_detection` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_missing_changelog_detection` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_changelog_version_matching_and_allow_unreleased` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_adr_coverage_detection` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_changelog_parser_helper` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_real_workspace_release_readiness` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_cli_check_release_integration` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_unformatted_code_detection_in_release_gatekeeper` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_wasm_policy_version_mismatch_detection_in_release_gatekeeper` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_format_gate_fails_closed_when_formatter_missing` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_wasm_policy_fails_closed_on_corrupt_bytecode` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_strict_release_gate_fails_closed_when_evidence_report_missing` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_package_json_key_order_preservation_on_update` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_release_archive_staging_moves_done_tasks_updates_specs_and_rolls_back` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_cli_release_prepare_dry_run_previews_archive_and_respects_no_archive` | `RedCheckpointVerified` | `1feae56ffad976cf...` | `2026-11-14T17:18:19+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_14_0` | `RedCheckpointVerified` | `8b1172de0151fbec...` | `2026-11-08T22:27:21+01:00` |
| `test_ast_scans_struct_fields_enum_variants_and_relationships` | `RedCheckpointVerified` | `9b8cab0c4e31c6b7...` | `2026-11-08T22:15:10+01:00` |
| `test_ast_scans_doc_commented_struct_fields_enum_variants_and_relationships` | `RedCheckpointVerified` | `9b8cab0c4e31c6b7...` | `2026-11-08T22:15:10+01:00` |
| `test_conceptual_mermaid_filters_errors_and_options_while_detailed_keeps_them` | `RedCheckpointVerified` | `9b8cab0c4e31c6b7...` | `2026-11-08T22:15:10+01:00` |
| `test_ast_scans_trait_implementation_realization_and_strong_enums` | `RedCheckpointVerified` | `9b8cab0c4e31c6b7...` | `2026-11-08T22:15:10+01:00` |
| `test_ast_shadowing_immunity_prevents_test_mocks_from_overwriting_domain_models` | `RedCheckpointVerified` | `9b8cab0c4e31c6b7...` | `2026-11-08T22:15:10+01:00` |
| `test_xgauntlet_repo_conceptual_domain_model_relationships` | `RedCheckpointVerified` | `9b8cab0c4e31c6b7...` | `2026-11-08T22:15:10+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_13_2` | `RedCheckpointVerified` | `24d16e87708d41a2...` | `2026-11-08T15:19:13+01:00` |
| `test_architecture_config_parsing_from_toml` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_passes_on_compliant_workspace` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_fails_on_monolithic_production_file` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_fails_on_monolithic_test_file` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_honors_explicit_exemption` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_fails_if_exemption_ceiling_exceeded` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_catches_forbidden_tokens` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_catches_forbidden_imports` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_fails_when_exemption_lacks_adr` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_fails_when_exemption_adr_not_found` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_check_fails_when_exemption_adr_is_not_accepted` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_architecture_config_parsing_from_toml_with_adr` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_gate_b_1_level_slice_sibling_and_glob_exemption` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_mermaid_class_diagram_generation_conceptual` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_mermaid_class_diagram_detailed_includes_technical_structs` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_glossary_drift_detects_orphan_models_missing_in_context` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_glossary_drift_passes_when_all_models_defined_in_context` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_glossary_drift_detects_prohibited_avoid_synonyms_in_fields` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_check_spec_supports_1_level_slice_without_subdomain` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_glossary_drift_supports_parenthetical_aliases_and_dogfoods_workspace` | `RedCheckpointVerified` | `6dfbcc2100981406...` | `2026-11-08T14:57:50+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_13_1` | `RedCheckpointVerified` | `df6785ad3278087b...` | `2026-11-08T13:00:26+01:00` |
| `test_workspace_manifests_synchronized_to_version_0_13_0` | `RedCheckpointVerified` | `13b3f4cc8f63845d...` | `2026-11-08T12:56:25+01:00` |
| `test_paths_config_default_diagram_file` | `RedCheckpointVerified` | `a00ae1cd4b5d35aa...` | `2026-11-08T12:45:47+01:00` |
| `test_verify_save_generates_architecture_mermaid` | `RedCheckpointVerified` | `a00ae1cd4b5d35aa...` | `2026-11-08T12:45:47+01:00` |
| `test_verify_save_skips_when_diagram_file_empty` | `RedCheckpointVerified` | `a00ae1cd4b5d35aa...` | `2026-11-08T12:45:47+01:00` |
| `test_scaffold_gauntlet_toml_contains_architecture_guidance` | `RedCheckpointVerified` | `6c0e45497d42950a...` | `2026-11-08T11:58:40+01:00` |
| `test_readme_documents_architecture_gates_and_safe_mode` | `RedCheckpointVerified` | `6c0e45497d42950a...` | `2026-11-08T11:58:40+01:00` |
| `test_readme_documents_brownfield_migration_blueprint` | `RedCheckpointVerified` | `6c0e45497d42950a...` | `2026-11-08T11:58:40+01:00` |
| `test_fast_track_worktree_inverse_proof_born_green_rejection` | `RedCheckpointVerified` | `03220af534fef745...` | `2026-11-01T18:40:44+01:00` |
| `test_always_passes` | `RedCheckpointVerified` | `03220af534fef745...` | `2026-11-01T18:40:44+01:00` |
| `test_in_flight_staging_skips_dirty_worktree_but_enforces_strict_verification` | `RedCheckpointVerified` | `fc39acdeb3956d58...` | `2026-11-01T14:43:34+01:00` |
| `test_ratchet_enforcement_rejects_unauthorized_ceiling_inflation` | `RedCheckpointVerified` | `b62800e1576998b6...` | `2026-10-25T21:21:37+01:00` |
| `test_ratchet_enforcement_accepts_authorized_ceiling_inflation` | `RedCheckpointVerified` | `b62800e1576998b6...` | `2026-10-25T21:21:37+01:00` |
| `test_ratchet_enforcement_rejects_inflation_exceeding_authorized_limit` | `RedCheckpointVerified` | `b62800e1576998b6...` | `2026-10-25T21:21:37+01:00` |
| `test_ratchet_enforcement_allows_lowered_or_unchanged_ceilings` | `RedCheckpointVerified` | `b62800e1576998b6...` | `2026-10-25T21:21:37+01:00` |
| `test_ratchet_enforcement_allows_new_exemption_with_valid_adr` | `RedCheckpointVerified` | `b62800e1576998b6...` | `2026-10-25T21:21:37+01:00` |
| `test_ratchet_enforcement_skips_in_non_git_workspace_with_notice` | `RedCheckpointVerified` | `b62800e1576998b6...` | `2026-10-25T21:21:37+01:00` |
| `test_ratchet_enforcement_fails_closed_when_git_baseline_unreadable` | `RedCheckpointVerified` | `b62800e1576998b6...` | `2026-10-25T21:21:37+01:00` |
| `test_migration_injects_canonical_telemetry_format` | `RedCheckpointVerified` | `845eb4d02ba21f7d...` | `2026-10-25T20:34:52+01:00` |
| `test_migration_normalizes_defective_harness_hook_and_is_idempotent` | `RedCheckpointVerified` | `845eb4d02ba21f7d...` | `2026-10-25T20:34:52+01:00` |
| `test_migration_normalizes_legacy_harness_antigravity` | `RedCheckpointVerified` | `845eb4d02ba21f7d...` | `2026-10-25T20:34:52+01:00` |
| `test_migration_merges_simultaneous_legacy_and_modern_groups_without_data_loss` | `RedCheckpointVerified` | `845eb4d02ba21f7d...` | `2026-10-25T20:34:52+01:00` |
| `test_doctor_fix_reports_migration_errors_truthfully` | `RedCheckpointVerified` | `845eb4d02ba21f7d...` | `2026-10-25T20:34:52+01:00` |
| `test_preflight_leaves_working_tree_untouched_during_test_run` | `RedCheckpointVerified` | `f0c1287911ae91dd...` | `2026-10-25T20:19:28+01:00` |
| `test_preflight_runs_in_isolated_worktree_and_cleans_up` | `RedCheckpointVerified` | `f0c1287911ae91dd...` | `2026-10-25T20:19:28+01:00` |
| `test_preflight_does_not_resurrect_deleted_production_file` | `RedCheckpointVerified` | `f0c1287911ae91dd...` | `2026-10-25T20:19:28+01:00` |
| `test_preflight_baseline_excludes_untracked_production_files` | `RedCheckpointVerified` | `f0c1287911ae91dd...` | `2026-10-25T20:19:28+01:00` |
| `test_preflight_fails_closed_without_head` | `RedCheckpointVerified` | `f0c1287911ae91dd...` | `2026-10-25T20:19:28+01:00` |
| `test_doctor_warns_on_legacy_hooks_namespace_and_missing_preinvocation` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_doctor_warns_on_legacy_evidence_file_in_gauntlet_toml` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_doctor_passes_when_hooks_and_evidence_are_modern` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_doctor_fix_flag_auto_remediates_governance_issues` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_migration_engine_dry_run_does_not_modify_disk` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_migration_engine_modernizes_hooks_preserving_custom_matchers` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_migration_engine_modernizes_gauntlet_toml_preserving_custom_layers` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_migration_engine_scaffolds_missing_adr_template` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_runtime_backward_compatibility_with_legacy_hooks_namespace` | `RedCheckpointVerified` | `f18b5278ca4d2b25...` | `2026-10-25T17:47:22+01:00` |
| `test_session_lineage_trail_genesis_and_chaining` | `RedCheckpointVerified` | `9e57b6c459f4004b...` | `2026-10-25T15:00:27+01:00` |
| `test_session_lineage_tamper_detection` | `RedCheckpointVerified` | `9e57b6c459f4004b...` | `2026-10-25T15:00:27+01:00` |
| `test_verification_report_backward_compatibility` | `RedCheckpointVerified` | `9e57b6c459f4004b...` | `2026-10-25T15:00:27+01:00` |
| `test_evidence_markdown_renders_lineage_table` | `RedCheckpointVerified` | `9e57b6c459f4004b...` | `2026-10-25T15:00:27+01:00` |
| `test_checkpoint_engine_appends_lineage` | `RedCheckpointVerified` | `9e57b6c459f4004b...` | `2026-10-25T15:00:27+01:00` |
| `test_adr_with_complete_okf_header_validates_ok` | `RedCheckpointVerified` | `808853cea2e5c9a3...` | `2026-10-25T17:01:02+01:00` |
| `test_adr_without_generated_gives_generated_missing_error` | `RedCheckpointVerified` | `808853cea2e5c9a3...` | `2026-10-25T17:01:02+01:00` |
| `test_adr_with_invalid_actor_gives_invalid_actor_error` | `RedCheckpointVerified` | `808853cea2e5c9a3...` | `2026-10-25T17:01:02+01:00` |
| `test_adr_with_invalid_timestamp_gives_invalid_timestamp_error` | `RedCheckpointVerified` | `808853cea2e5c9a3...` | `2026-10-25T17:01:02+01:00` |
| `test_adr_with_missing_verified_gives_warning_not_error` | `RedCheckpointVerified` | `808853cea2e5c9a3...` | `2026-10-25T17:01:02+01:00` |
| `test_check_all_adrs_skips_template_and_readme` | `RedCheckpointVerified` | `808853cea2e5c9a3...` | `2026-10-25T17:01:02+01:00` |
| `test_scaffold_template_includes_generated_and_verified` | `RedCheckpointVerified` | `808853cea2e5c9a3...` | `2026-10-25T17:01:02+01:00` |
| `test_xgauntlet_own_adrs_validate_cleanly` | `RedCheckpointVerified` | `808853cea2e5c9a3...` | `2026-10-25T17:01:02+01:00` |
| `test_extract_test_identifiers_polyglot` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_synchronous_case` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_asynchronous_worker` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_inline_definition` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_detect_born_green_tests_in_git_diff` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_initial_requirement` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_sneaky_born_green_requirement` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_inverse_preflight_detects_tautological_test` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_inverse_preflight_verifies_legitimate_test` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_checkpoint_green_fails_closed_on_born_green_with_strict_provenance` | `RedCheckpointVerified` | `b02ab9f2e3aea63d...` | `2026-10-25T15:50:03+01:00` |
| `test_collect_task_test_provenance_and_verification_report` | `InversePreflightVerified` | `c46f890b2d9b738e...` | `2026-10-25T15:07:56Z` |
| `test_doctor_warns_on_tsc_no_emit_in_composite_typescript_repo` | `RedCheckpointVerified` | `ccdb618c81ed206d...` | `2026-10-25T17:21:56+01:00` |
| `test_doctor_passes_when_composite_typescript_uses_tsc_b` | `RedCheckpointVerified` | `ccdb618c81ed206d...` | `2026-10-25T17:21:56+01:00` |
| `test_detect_composite_typescript_tsconfig_content` | `RedCheckpointVerified` | `ccdb618c81ed206d...` | `2026-10-25T17:21:56+01:00` |
| `test_detect_composite_typescript_in_workspace` | `RedCheckpointVerified` | `ccdb618c81ed206d...` | `2026-10-25T17:21:56+01:00` |
| `test_scaffold_init_composite_typescript_generates_tsc_b` | `RedCheckpointVerified` | `ccdb618c81ed206d...` | `2026-10-25T17:21:56+01:00` |
| `test_scaffold_init_standard_typescript_generates_tsc_no_emit` | `RedCheckpointVerified` | `ccdb618c81ed206d...` | `2026-10-25T17:21:56+01:00` |
| `test_canonical_pre_invocation_cmd_single_source_of_truth` | `InversePreflightVerified` | `e63e0e0ec71fb4c6...` | `2026-10-25T19:39:49Z` |
| `test_verify_fail_fast_incomplete_allow_incomplete_opt_in_and_verify_active_env` | `RedCheckpointVerified` | `579dc44dc7116c60...` | `2026-12-22T11:21:02+01:00` |
| `test_ac1_checkpoint_scope_violation_leaves_git_index_untouched` | `RedCheckpointVerified` | `579dc44dc7116c60...` | `2026-12-22T11:21:02+01:00` |
| `test_ac2_verify_syncs_diagrams_before_manifest_pre_without_stale_evidence` | `RedCheckpointVerified` | `579dc44dc7116c60...` | `2026-12-22T11:21:02+01:00` |
| `test_ac3_verify_fail_fast_on_unresolved_criteria_and_sets_verify_active_env` | `RedCheckpointVerified` | `579dc44dc7116c60...` | `2026-12-22T11:21:02+01:00` |
| `test_ac4_green_checkpoint_surfaces_structural_god_file_warning` | `RedCheckpointVerified` | `579dc44dc7116c60...` | `2026-12-22T11:21:02+01:00` |

---

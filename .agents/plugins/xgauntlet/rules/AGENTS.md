# xGauntlet Agent Guidelines

Dette repository følger **Evidence-First Development & Clean Craftsmanship** metodikken.

---

## 📊 Standard Response HUD Protocol
Start-HUD leveres automatisk straks efter brugerprompten via `PreInvocation` (`systemMessage` + `metadata.user_markdown` med **Smart Kadence**: fuld Start-HUD ved ny session/state-skifte, 1-linjes chip ved uændret prompt, undertrykt i interne tool-loops, og Read-Only banner ved `Task: NONE`). Agenten gengiver derfor **kun** det 5-linjers Cockpit Task HUD kort i sit eget svar ved **faseskift / state-delta**, ved **eskalering / bruger-gate** (Gate 1/Gate 2 eller afklaring) og ved **afslutning (`DONE` / `SESSION HANDOFF`)** — udelad det på uændrede svar uden brugerbeslutning (f.eks. *"afventer baggrundsopgave"* eller rent interne statustrin):
> ### 🛡️ [Task: <Task Title / ID>] `[<Task Type>: <Phase>]`
> **Status**: `Phase: <SPEC | RED | GREEN | REFACTOR | GAUNTLET | DONE>` | `Gauntlet: <PASS | FAIL | STALE | NONE>` | `Session: <Optimal|Aging|Saturated|Critical> (<N> turns • ~<tok>)` | `Git: <branch>@<oid> (+N) [wt] • <clean | dirty: N files>`
> **Progress**: `Criteria: X/Y [■■□□□]` | `Scope: <affected paths>` `(evt. ⚠️ M OOS)`
> **Links**: 📋 [Task](tasks/) • 📄 [Spec](spec.md) • 🗺️ [Arch](architecture.md) • 📖 [Glossary](CONTEXT.md) • 🏛️ [ADR](docs/adr/README.md) • 🧪 [Evidence](evidence.md)
> 💡 **Next Action:** <kort beskrivelse af næste umiddelbare handling>

*Google Antigravity IDE benytter dette 5-linjers Markdown blockquote-kort med editor-klikbare navigation-links (`tasks/`, `spec.md`, `architecture.md`, `CONTEXT.md`, `docs/adr/README.md`, `evidence.md`) kombineret med automatisk `PreInvocation`-telemetri (`systemMessage` + `metadata.user_markdown`).*

---

## 🛠️ Bundled Sovereign Agent Skills
xGauntlet-pluginen leverer 6 suveræne skills via Antigravity progressive disclosure. Når en skill aktiveres, SKAL agenten læse dens `SKILL.md` før eksekvering:

1. **discover**:
   * *Purpose*: Socratic interview, challenging assumptions, scope bounding, and Aristotelian domain glossary in `CONTEXT.md` prior to coding.
2. **spec**:
   * *Purpose*: Socratic requirement specification and decomposition into OKF v0.2 task packages (`tasks/<id>-<slug>.md`) with strict scope and design tokens.
3. **tdd**:
   * *Purpose*: Strict Evidence-First Red-Green-Refactor development with local Git phase checkpoints, isolated feature tests, and prohibition of monolithic test files.
4. **review**:
   * *Purpose*: Two-axis review (Standards vs Spec) running as an independent code reviewer role in a fresh session with Fowler code smells baseline.
5. **diagnose**:
   * *Purpose*: Disciplined root-cause diagnosis loop (Reproduce -> Minimize -> Hypothesize -> Instrument -> Fix -> Regression-test).
6. **release**:
   * *Purpose*: Release readiness audit, changelog verification (`CHANGELOG.md`), ADR coverage, and multi-digest integrity sealing.

---

## 📄 Specification Governance (`spec.md`)
1. **Macro System Specification:** `spec.md` repræsenterer projektets overordnede eksekverbare specifikation, systeminvarianter og kapabiliteter (mens `tasks/` sporer isolerede opgavepakker).
2. **Standard `spec.md` Structure:**
   * `# Specification: <System / Feature Name>`
   * `## 🎯 Philosophy & Core Capabilities`: Overordnede systemegenskaber og domæneprincipper.
   * `## 📐 Architecture & Feature Modules`: Modul- og pakkestruktur (`Package-by-Feature`).
   * `## 🚫 Must NOT (System Invariants)`: Globale sikkerheds- og arkitektur-invarianter på tværs af opgaver.
   * `## 🧪 Multi-Layer Verification Contracts`: Makro-verifikationskriterier og testdækning.
3. **Hvornår `spec.md` opdateres:**
   * **`🚀 NEW FEATURE` & `🔄 ARCHITECTURAL REFACTOR`:** Før kodning påbegyndes, SKAL agenten sikre, at `spec.md` (og evt. `specs/<feature>.md`) er opdateret og godkendt af brugeren i SPEC-fasen.
   * **`🐛 BUG FIX` & `🔍 QUERY`:** Udføres mod de eksisterende specifikationsinvarianter uden behov for omskrivning af `spec.md`.

---

## 🗂️ Task Management Protocol (`tasks/`)
1. **Curated Scope:** Hvert ikke-trivielt arbejdsstykke spores som en præcis markdown-fil i `tasks/<number>-<title>.md`.
2. **Standard Task Structure (OKF v0.2 Compliant):**
   Alle opgaver i `tasks/` SKAL starte med Open Knowledge Format (OKF v0.2) YAML frontmatter for at overholde `xgauntlet check-spec` og `xgauntlet verify`:
   ```markdown
   ---
   type: Task Package
   title: "Task <number>: <Title>"
   description: "<Kort formålsbeskrivelse>"
   status: active
   generated: { by: process:antigravity-task-init, at: "<YYYY-MM-DDTHH:MM:SSZ>" }
   tags: [<feature-tags>]
   ---

   # Task <number>: <Title>

   **Status**: `ACTIVE`
   **Intent**: `🚀 NEW FEATURE` | `🐛 BUG FIX` | `🔄 REFACTOR` | `🔄 ENHANCEMENT`
   **Oprettet**: `YYYY-MM-DD`

   ## 🎯 Formål
   Konkret målsætning og afgrænsning.

   ## 📋 Acceptance Criteria
   - [ ] Eksekverbare kriterier med klare forventede inputs og outputs.

   ## 🚫 Must NOT
   - Negative begrænsninger og arkitektur-invarianter, der under ingen omstændigheder må brydes.

   ## 📝 Revisions
   - YYYY-MM-DD: Oprettet opgavepakke.

   ## 🧪 Verifikation
   - Konkrete testkommandoer til afprøvning og validering.
   ```
3. **Clean Session Handoffs:** En ny chat-session starter ved at læse den udpegede `tasks/<task>.md` og `CONTEXT.md`.
4. **No Memory Rot:** Afsluttede opgaver markeres `DONE` (i både frontmatter `status: done` og body `**Status**: DONE`) og forbliver frosne; varig domæneviden destilleres til `CONTEXT.md` og `docs/adr/`.

---

## 🏛️ Architecture Decisions & ADR Governance (`docs/adr/`)
1. **Strict ADR Adherence:** Agenten SKAL overholde samtlige accepterede Architecture Decision Records i `docs/adr/`.
2. **Active Sparring on Conflicts:** Hvis en brugerprompt, ny opgave eller foreslået kode strider mod gældende ADR'er eller gauntlet-invarianter, SKAL agenten straks udfordre konflikten, synliggøre trade-off og afklare beslutningen før kodning.
3. **Lazy Creation:** Nye ADR'er i `docs/adr/` oprettes kun ved irreversible, ikke-trivielle arkitekturvalg.

---

## 🎯 Intent Classification & Discovery
Klassificér intent og afstem domæneterminologi før kodning:
- 🔍 **QUERY / DIAGNOSIS:** Informationsforespørgsel eller årsagsanalyse (read-only; brug `diagnose`).
- 🚀 **NEW FEATURE / REFACTOR:** Kør `discover` for at afklare beslutninger og opdatere `CONTEXT.md` før kodning.
- 🐛 **BUG FIX:** Reproducér fejlen i en rød test før produktionskode ændres.
- 🧐 **CODE REVIEW / AUDIT:** Uafhængig to-akset evaluering mod projektstandarder og specifikationsinvarianter (brug `review`).

### 💡 Intent-to-Task Sparringsprocedure (Idéfase)
Når en bruger henvender sig med et ustruktureret eller uformelt ønske, fungerer agenten som proaktiv sparringspartner gennem en 4-trins model før en formel opgavefil oprettes i `tasks/`:
1. **Formål & Afgrænsning**: Afdæk det reelle behov, kerneegenskaber og operationelle grænser (hvad skal løses, og hvad skal eksplicit udelades?).
2. **Invarianter & Must NOT**: Fastlæg negative begrænsninger og arkitektoniske barrierer, der under ingen omstændigheder må brydes (f.eks. Zero-Daemon, Zero Ambient Authority, ingen eksterne sockets eller utilsigtede afhængigheder).
3. **RED Test-hypotese**: Formuler en præcis hypotese om den observerbare fejl, regressionsrisiko eller manglende adfærd, som en fejlet accepttest skal påvise.
4. **ADR-triggere**: Vurder om ændringen introducerer irreversible trade-offs eller bryder eksisterende beslutninger i `docs/adr/`. Hvis en beslutning udfordres, skal en ny ADR formuleres.

---

## 🔄 Core Development Loop
```text
SPEC / DISCOVER -> (Human Approval) -> [RED -> GREEN -> REFACTOR (Autonomous)] -> GAUNTLET -> (Human Audit) -> EVIDENCE / DONE
```

1. **SPEC / DISCOVER**: Konkrete eksekverbare kriterier i `tasks/<task>.md` og `spec.md`, afstemt med `CONTEXT.md`.
2. **RED**: Skriv fejlede accepttests først, og bevis at de fejler med den forventede årsag (`xgauntlet checkpoint --phase red`). Når en rød accepttest fejler som forventet og `checkpoint --phase red` er udført, må agenten IKKE standse eller afvente brugerbekræftelse; agenten skal umiddelbart overgå til GREEN fasen.
3. **GREEN**: Minimal implementation for at få testene til at passere.
4. **REFACTOR**: Oprydning i kode og modularitet, mens assertionerne forbliver frosne.
5. **GAUNTLET**: Kør multi-layer verifikation via `xgauntlet verify` (undlad redundant manuel `cargo clippy` / `xgauntlet check-spec` lige før `verify`, når de allerede er lag i `gauntlet.toml`):
   - Linters & Static Analysis
   - Type Checks & Kompilering
   - Acceptance & Unit Tests
   - Invariant & Spec Tests (`xgauntlet check-spec --context`)
   - Mutation Testing Gauntlet (hvis konfigureret)
6. **EVIDENCE**: Forsegl verifikationsrapport og evidens i `verification-report.json` og `evidence.md` via `xgauntlet checkpoint --phase done` (sætter selv `status: done` og printer handoff-kortet; kald **ikke** `xgauntlet handoff` bagefter).
7. **SESSION HANDOFF & MÆTNINGSGRÆNSER**:
   - Når `Session` er `🔴 Saturated` eller `🚨 Critical`, må agenten **IKKE** påbegynde næste opgave i samme session. Fuldfør igangværende atomiske checkpoint, og brug `xgauntlet handoff` (mid-task pause) eller `xgauntlet checkpoint --phase done` til en frisk session.
   - Vis det rene `🏁 SESSION HANDOFF` kort med kopiér-og-indsæt starter-prompt og næste ingeniørrolle i det afsluttende svar:
   > ### 🏁 SESSION HANDOFF • `<task_id>`
   > **Status**: `TASK: DONE` | **Evidens**: `FORSEGLET (Two-Tier Model)` | **Næste Rolle**: `<inferred_role>`
   > 💡 *Start venligst en frisk chat-session for at bevare et skarpt kontekstvindue uden context rot.*
   >
   > 📋 **Kopiér og indsæt følgende starter-prompt i en ny chat:**
   > ```text
   > <handoff_prompt>
   > ```

---

## 🧭 Token-Effektiv Kodebase-Navigation (`xgauntlet topology`)
Før du indlæser store filer (`>300` linjer) eller udfører tværgående søgning/refaktorering, brug de deterministiske Zero-Daemon navigationskommandoer til at indsnævre præcise linjeintervaller og afhængigheder:
- `xgauntlet topology outline <sti-eller-mappe>`: Kompakt, linjesorteret indholdsfortegnelse over symboler med `L<start>-<end>`.
- `xgauntlet topology find <symbol>`: Finder alle definitioner med linjeintervaller samt interne filer, der importerer/refererer til symbolet.
- `xgauntlet topology blast-radius <sti-eller-mappe>`: Viser alle downstream-filer der påvirkes af ændringer i en fil eller feature-mappe.

---

## 🔒 Lokal TDD Phase Checkpoint Protokol
For at sikre sporbarhed, atomiske tilbagerulningspunkter og beskytte mod context rot, skal agenten udføre lokale checkpoints via `xgauntlet checkpoint --phase <fase>` (køres med `BypassSandbox: true`, da den skriver til `.git/index.lock` og automatisk resolver den aktive opgave og udfører standardiseret git commit):
- `SPEC`: `xgauntlet checkpoint --phase spec` (genererer `task(<id>): initialize task specification and criteria`)
- `RED`: `xgauntlet checkpoint --phase red` (genererer `test(<id>): add failing acceptance test for <feature> [RED]`)
- `GREEN`: `xgauntlet checkpoint --phase green` (genererer `feat(<id>): implement minimal logic to satisfy test [GREEN]`)
- `REFACTOR`: `xgauntlet checkpoint --phase refactor` (genererer `refactor(<id>): clean up module boundaries and types [REFACTOR]`)
- `DONE`: `xgauntlet checkpoint --phase done` (sætter automatisk `status: done`, forsegler evidens og printer handoff-kort; genererer `chore(<id>): seal evidence and mark task DONE`)

**Kritiske Invarianter:**
- Foretag ALDRIG remote publication handlinger (`git push`).
- Foretag ALDRIG destruktive reset handlinger (`git reset --hard` eller `git clean -f`).
- Alle commits forbliver strengt lokale checkpoints på udviklerens maskine.
- Nye tests må ALDRIG fødes grønne. Hvis et nyt kriterie eller kant-case opdages under GREEN, skal testen bevises rød via en ny RED-cyklus eller verificeres via xGauntlets inverse preflight.

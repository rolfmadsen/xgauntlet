---
name: spec
description: Sokratisk kravsspecifikation, nedbrydning i OKF v0.2 opgavepakker (tasks/<id>-<slug>.md) med obligatorisk scope, test_refs og tilgængelige design tokens (WAI 2.0 / WCAG AA).
---

# Sovereign Skill: spec

Fase 2 i xGauntlets Agentic SDLC: **Specification & Task Binding**.

Denne skill forvandler den fælles forståelse fra `discover` til en formel, maskinelt validerbar OKF v0.2 opgavepakke i `tasks/<number>-<slug>.md`.

---

## 📐 Krav til OKF v0.2 Opgavepakker

Hver opgave SKAL starte med komplet YAML frontmatter og overholde følgende regler:

```markdown
---
type: Task Package
title: "Task <number>: <Title>"
description: "<Kort formålsbeskrivelse>"
status: active
generated: { by: process:antigravity-task-init, at: "<YYYY-MM-DDTHH:MM:SSZ>" }
tags: [<feature-tags>]
scope:
  - "crates/<crate>/src/features/<feature>/**"
test_refs:
  - "crates/<crate>/tests/<feature>_test.rs"
---

# Task <number>: <Title>

**Status**: `ACTIVE`
**Intent**: `🚀 NEW FEATURE` | `🐛 BUG FIX` | `🔄 REFACTOR` | `🔄 ENHANCEMENT`
**Oprettet**: `YYYY-MM-DD`

## 🎯 Formål
Konkret målsætning og operationel afgrænsning.

## 📋 Acceptance Criteria
- [ ] **AC1**: Eksekverbart kriterium med klart input og forventet output.
- [ ] **AC2**: Tilgængelighed og Design Tokens (hvis UI berøres: WCAG AA >= 4.5:1 kontrast og genbrug af tokens).

## 🚫 Must NOT
- Negative begrænsninger og arkitekturinvarianter (f.eks. forbud mod giga-filer over 800 linjer).

## 📝 Revisions
- YYYY-MM-DD: Task initialiseret.

## 🧪 Verifikation
- Specifikke testkommandoer til validering.
```

---

## 🛡️ Arkitektoniske Invarianter i Spec
0. **Token-Effektiv Scope-Afdækning:** Før store filer (`>300` linjer) eller brede `grep`-runder, indsnævr `scope` og berørte moduler via `xgauntlet topology outline <sti>`, `xgauntlet topology find <symbol>` og `xgauntlet topology blast-radius <sti-eller-mappe>`.
1. **Deterministisk Scope:** Hver opgave SKAL deklarere `scope: [...]`. Agenter blokeres fysisk af WASM policy motoren, hvis de forsøger at skrive til filer uden for dette scope.
2. **Anti-Monolit Test Refs:** Hver opgave SKAL have isolerede testfiler i `test_refs: [...]`. `check-spec` forbyder deklaration af testfiler over 1.000 linjer. For Rust-workspaces understøttes modul-baserede accepttests under én samlet harness (`tests/features.rs` / `tests/features/*.rs`).
3. **Fast-Track Bugfix Bounding:** Opgaver med `intent: bug` kvalificerer til den accelererede Fast-Track Lane jf. ADR 0011, hvis `scope` indeholder højst 3 kildefiler (`scope.len() <= 3`) og ingen ADR- eller `gauntlet.toml`-filer berøres.
4. **Design Tokens & WAI 2.0:** UI-komponenter må ALDRIG indeholde rå farveværdier eller ad-hoc styling. Alle farver, typografi og afstande skal referere til projektets design-tokens.
5. **De 4 Universelle Lag & Levende Feature-Specifikationer (`app -> features -> core -> shared` & `spec_ref`):**
   - **De 4 Lag (`app -> features -> core -> shared`):** Top-down envejs-imports håndhæves af `xgauntlet check-architecture` (`LayerDirectionViolation`, `CrossFeatureImportViolation`, `ForbiddenCoreImportViolation`).
   - **Feature -> Task (`spec_ref` — 1- eller 2-niveau, scope-bevidst):** Aktive feature/enhancement/bug tasks, hvis `scope` berører `architecture.feature_root`, binder til deres levende feature-specifikation i enten 1-niveau (`specs/<feature>.md` via `feature` og `spec_ref`) eller 2-niveau (`specs/<domain>/<feature>.md` via `subdomain`/`domain`, `feature` og `spec_ref`, f.eks. `xgauntlet task new <slug> --feature <feature> [--subdomain <domain>]`). Tværgående opgaver (f.eks. `.agents/**`, `docs/**`, CLI), der ikke berører `feature_root`, kræver ingen kunstig `specs/<feature>.md`.
   - **To-vejs sporbarhed (Applikation $\leftrightarrow$ Feature $\leftrightarrow$ Task):** `spec.md` danner landkortet over applikationen og linker til `specs/<feature>.md` (featurens nu-tilstand), som igen vedligeholder `## 📋 Relaterede Tasks` med links til de opgaver, der har formet featuren.
6. **Shift-Left & Post-Implementation Gatekeeper:** Opgaven valideres før kodning med `xgauntlet check-spec -t <id>`, og derefter committes `SPEC`-checkpoint med `xgauntlet checkpoint --phase spec` (`BypassSandbox: true`, da den skriver til `.git/index.lock`). Efter `GREEN` verificeres kildemodeller mod `CONTEXT.md` og arkitekturgrænser (`max_file_lines = 800`, `production_sloc <= 400`, `fan-out <= 10`) i `xgauntlet verify`.

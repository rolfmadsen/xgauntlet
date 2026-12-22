---
type: Task Package
title: "Task 130: Evaluate Open Knowledge Format (OKF) v0.3 Compatibility & Await v1.0"
description: "Fasthalde arkitekturvurderingen mellem OKF v0.2 og v0.3 med anbefaling om at afvente OKF v1.0 (Spor A) samt krav og afgrænsning for en evt. senere bagudkompatibel v0.3/v1.0-opgradering (Spor B)."
status: draft
intent: enhancement
feature: tasks
spec_ref: "specs/tasks.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T12:50:00Z" }
tags: [okf, governance, tasks, adr, compatibility, backlog]
scope:
  - "tasks/130-evaluate-okf-v0-3-and-v1-0-upgrade.md"
  - "crates/xgauntlet-core/src/features/tasks/okf.rs"
  - "crates/xgauntlet-core/src/features/tasks/validator.rs"
  - "specs/tasks.md"
  - "CONTEXT.md"
  - "crates/xgauntlet-core/tests/tasks_engine_test.rs"
  - "crates/xgauntlet-core/tests/adr_validation_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/tasks_engine_test.rs"
  - "crates/xgauntlet-core/tests/adr_validation_test.rs"
---

# Task 130: Evaluate Open Knowledge Format (OKF) v0.3 Compatibility & Await v1.0

**Status**: `DRAFT`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-12-22`

---

## 🎯 Formål

Fasthalde beslutningen om at følge **Spor A (Afvent OKF v1.0 / reelt eksternt interoperabilitetsbehov)** i stedet for at migrere for tidligt til pre-1.0 **OKF v0.3**, samt bevare alle arkitekturvurderinger, trade-offs og genaktiverings-triggere samlet ét sted, så arbejdet kan genoptages uden gentaget analyse.

Så længe det udelukkende er `xgauntlet` selv, der parser `tasks/*.md` og `docs/adr/*.md`, giver et versionsskift til pre-1.0 v0.3 (hvor minor-versioner jf. OKF §12 må indeholde breaking changes) begrænset brugerværdi i forhold til risikoen for dobbeltmigrering ved v0.4+/v1.0.

---

## 🧭 Arkitekturvurdering: OKF v0.2 vs. v0.3 (2026-12-22)

| OKF v0.3 ændring | Status i `xgauntlet` i dag | Konsekvens / Risiko |
|---|---|---|
| **Breaking #1 (§6.2): Relative stier** uden ledende `/` opløses relativt til *filens egen mappe* (ikke bundle-roden) | `scope`, `test_refs` og `spec_ref` i `tasks/*.md` er **repo-rod-relative** (f.eks. `spec_ref: "specs/gauntlet.md"` fra `tasks/129-*.md`) | **Høj risiko ved naiv opgradering:** Ville bryde bagudkompatibilitet på tværs af både `xgauntlet` og `kant` (200+ tasks) samt ved arkivering til `tasks/archive/`. |
| **Breaking #2 (§5.3): Trust-tier** tæller kun `verified`-poster hvor `verified.at >= generated.at` | `okf.rs` og `validator.rs` tjekker pt. kun om feltet `verified` findes (`has_verified`), ikke tidsstemplet | **Reelt kvalitetsløft:** Forhindrer falsk tryghed fra forældede verifikationer på opdaterede ADR'er/specs. |
| **Extension-model (`x-<producer>-<name>`) & bevarelse af ukendte nøgler** | `okf.rs` bruger bare nøgler (`scope`, `test_refs`, `intent`, `feature`, `spec_ref`), tolererer ukendte nøgler (`_ => {}`) og opdaterer `status` kirurgisk | Bare nøgler kan teoretisk kollidere med fremtidige OKF v0.4+/v1.0-felter, men tvungen omskrivning til `x-xgauntlet-*` giver høj støj og dårligere læsbarhed. |
| **Self-describing bundles (`index.md` med `okf_version: "0.3"` & `license`)** | Understøttes ikke i dag; `xgauntlet` opfatter hele repoet som governance-kontekst | Primært relevant, hvis eksterne OKF-consumers skal læse repoet som en OKF-bundle. |
| **`superseded_by` & RFC 2119 best-effort læsning** | **Allerede implementeret** i `okf.rs` og `validator.rs` | Intet arbejde for `superseded_by`. |

### Vurderede spor
1. **Spor A — Afvent OKF v1.0 / reelt interoperabilitetsbehov *(VALGT NU)*:**
   - Behold nuværende OKF v0.2-parser og -skabeloner uændret, indtil specifikation eller ekstern integration retfærdiggør en opgradering.
   - Undgår at migrere to gange, hvis OKF v0.4 eller v1.0 introducerer yderligere breaking changes.
2. **Spor B — Pragmatisk, bagudkompatibel opgradering *(Fremtidig eksekveringsmodel)*:**
   - Bevarer 100% bagudkompatibilitet for eksisterende v0.2-tasks i `xgauntlet` og `kant` (ingen tvungen omskrivning af `tasks/*.md`).
   - Tilføjer udvalgte forbedringer (§5.3 tidsstempel-valideret trust-tier, inline `verified: [...]`, `sources`, valgfri `x-xgauntlet-*`-aliaser, eksplicit sti-semantik i `specs/tasks.md` samt valgfri `okf_version`-genkendelse).
3. **Spor C — Fuld strikt v0.3-migrering *(FRARÅDES)*:**
   - Tvungne `x-xgauntlet-*`-nøgler og fil-relative stier for `scope`/`test_refs`/`spec_ref` bryder eksisterende tasks/skabeloner og forringer menneske- og agent-ergonomi uden proportional gevinst før OKF v1.0.

### Genaktiverings-triggere (hvornår denne `DRAFT` gøres `ACTIVE`)
- OKF når stabil **`v1.0`** (SemVer uden breaking minor-ændringer), **ELLER**
- Et konkret **eksternt OKF-værktøj** tages i brug mod `xgauntlet`- eller `kant`-repos, **ELLER**
- Der opstår et direkte behov for **§5.3 tidsstempel-valideret trust-tier** (`verified.at >= generated.at`) på ADR'er eller specs.

---

## 📋 Acceptance Criteria

*(Kriterier for en fremtidig eksekvering efter Spor B / OKF v1.0)*

- [ ] **AC1 (§5.3 Trust-Tier & Parsing):** `crates/xgauntlet-core/src/features/tasks/okf.rs` og `validator.rs` understøtter §5.3 aktuel trust-tier-validering (`verified.at >= generated.at`) samt parsing af inline `verified: [...]` og `sources`.
- [ ] **AC2 (Bagudkompatible Extensions):** Valgfri `x-xgauntlet-*`-aliaser understøttes for `scope`, `test_refs`, `intent`, `feature` og `spec_ref`, uden at eksisterende bare nøgler eller v0.2-tasks brydes.
- [ ] **AC3 (Eksplicit Sti-Semantik & `okf_version`):** `specs/tasks.md` dokumenterer tydeligt repo-rod-relative xGauntlet-felter (`scope`, `test_refs`, `spec_ref`) vs. §6.2 fil-relative OKF-referencer (`superseded_by`, `sources`) med v0.2-fallback, samt valgfri `okf_version`-genkendelse.
- [ ] **AC4 (Verifikation & Testdækning):** Accepttests i `crates/xgauntlet-core/tests/tasks_engine_test.rs` og `crates/xgauntlet-core/tests/adr_validation_test.rs` dækker nye regler samt v0.2-bagudkompatibilitet og består fuld `xgauntlet verify`.

---

## 🚫 Must NOT

- Må IKKE bryde eksisterende OKF v0.2 `tasks/*.md` eller `docs/adr/*.md` i `xgauntlet` eller downstream-repos som `kant`.
- Må IKKE tvinge `x-xgauntlet-*`-omskrivning eller fil-relative stier for `scope`, `test_refs` eller `spec_ref`.
- Må IKKE introducere breaking changes i task-/ADR-formatet før en eksplicit beslutning/ADR ved OKF v1.0.

---

## 📝 Revisions

- 2026-12-22: Oprettet som `DRAFT`-opgavepakke for at bevare OKF v0.2 vs. v0.3-analysen og beslutningen om at afvente OKF v1.0 (Spor A).

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 130`
- `cargo test -p xgauntlet-core --test tasks_engine_test --test adr_validation_test`
- `cargo run -p xgauntlet-cli -- verify --task 130`

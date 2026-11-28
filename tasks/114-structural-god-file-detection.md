---
type: Task Package
title: "Task 114: Deterministisk Strukturel God-File Detektion (SLOC, Fan-Out & AST-Kohæsion)"
description: "Design og implementer en deterministisk, zero-dependency komposit god-file-gate for alle 5 sprog (Rust, TS/JS, Python, Go, Java), baseret på produktions-SLOC, intern import-fan-out og LCOM4-kohæsionsklynger, med eksplicitte ADR 0015-exemptions og bagudkompatibilitet for max_file_lines."
status: done
intent: enhancement
feature: architecture
spec_ref: "specs/architecture.md"
generated: { by: process:antigravity-task-init, at: "2026-11-28T16:45:00Z" }
tags: [architecture, god-file, cohesion, ast, ratchets, adr]
scope:
  - "tasks/114-structural-god-file-detection.md"
  - "CONTEXT.md"
  - "docs/adr/0015-structural-god-file-detection-and-cohesion-gates.md"
  - "docs/adr/README.md"
  - "specs/architecture.md"
  - "spec.md"
  - "gauntlet.toml"
  - "crates/xgauntlet-core/src/lib.rs"
  - "crates/xgauntlet-core/src/features/architecture/**"
  - "crates/xgauntlet-core/src/features/config/models.rs"
  - "crates/xgauntlet-core/src/features/config/loader.rs"
  - "crates/gauntlet-policy-engine/src/**"
  - "crates/xgauntlet-cli/src/**"
test_refs:
  - "crates/xgauntlet-core/tests/structural_god_file_test.rs"
  - "crates/xgauntlet-core/tests/architecture_gate_test.rs"
  - "crates/xgauntlet-core/tests/architecture_ratchet_test.rs"
---

# Task 114: Deterministisk Strukturel God-File Detektion (SLOC, Fan-Out & AST-Kohæsion)

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-28`

---

## 🎯 Formål

Rå `max_file_lines`-grænser fører ofte til Goodhart's Law over for LLM'er (mekaniske splits i `helpers.rs`/`part2.rs`, fjernelse af docstrings/inline-tests eller konstant hævning af ratchet-lofter). Formålet med denne opgave er at designe og implementere en **100 % deterministisk, zero-dependency strukturel god-file-analyse** i `check-architecture` med fuld paritet på tværs af **alle 5 understøttede kodesprog (Rust, TypeScript/JS, Python, Go, Java)**:

1. **Zero-dependency polyglot scanner:** Hurtig, ren Rust-analyse (<3 ms overhead) uden eksterne parser-crates (`syn`, `tree-sitter`).
2. **Produktions-SLOC (ekskl. støj):** Tæl effektiv produktionskode pr. fil ekskl. blanklinjer, kommentarer/docstrings (inkl. Python `"""..."""`) og inline Rust `#[cfg(test)] mod tests`-blokke, så dokumentation og inline tests aldrig straffes.
3. **Intern Import Fan-Out (`max_internal_imports = 10`):** Mål hvor mange unikke interne workspace-moduler/features filen importerer fra (ekskl. standardbibliotek og eksterne pakker).
4. **LCOM4 Ansvarsklynger (`max_cohesion_clusters = 3`):** Beregn sammenhængen mellem filens egne typer/felter/klasser og funktioner/metoder for alle 5 sprog (blokbaseret for Rust/TS/Go, indrykningsbaseret for Python, klasse-metode/felt-graf for Java) og identificér uafhængige ansvarsklynger.
5. **Komposit AND-gate + ADR 0015:** En produktionsfil fejler kun `StructuralGodFileDetected`, hvis `production_sloc > max_production_sloc` (`400`) **OG** (`internal_import_fan_out > max_internal_imports` (`10`) **ELLER** `cohesion_clusters > max_cohesion_clusters` (`3`)). Eksisterende `max_file_lines = 800` bevares som råt sikkerhedsnet, og god-file-dispensation kræver eksplicitte ADR 0015-forankrede felter i `[[architecture.exemptions]]` (samt aktiveres via dogfooding i xGauntlets egen `gauntlet.toml`).

---

## 📋 Acceptance Criteria

- [x] **AC1 (Discover & ADR 0015-godkendelse):** Discover-sparring gennemført, `CONTEXT.md` opdateret med nye domænebegreber, og `ADR 0015` godkendt (`status: accepted`) med klare grænser (`400` SLOC, `10` interne imports, `3` klynger) og eksplicit exemptions-model.
- [x] **AC2 (Polyglot Produktions-SLOC & Intern Import Fan-Out):** Deterministisk SLOC-analyse (ekskl. blanklinjer, kommentarer, Python-docstrings og Rust `#[cfg(test)]`-blokke) og unik intern import-fan-out for alle 5 sprog (Rust, TypeScript/JS, Python, Go, Java).
- [x] **AC3 (Polyglot LCOM4 Ansvarsklynger & Komposit God-File Gate):** Deterministisk klynge-analyse (LCOM4 connected components) for alle 5 sprog + komposit AND-gate (`production_sloc > max_production_sloc` OG [`internal_import_fan_out > max_internal_imports` ELLER `cohesion_clusters > max_cohesion_clusters`]) med ny `ArchitectureFindingCategory::StructuralGodFileDetected` og konkrete split-hints (klyngenavne + koblede interne moduler).
- [x] **AC4 (Bagudkompatibel gauntlet.toml, ADR 0015-ratchets & Dogfooding):** Nye felter i `[architecture]` og `[[architecture.exemptions]]` understøttes i `parse_toml`/`render_toml`, eksisterende `max_file_lines`-tests forbliver grønne, god-file-ratchets valideres monotont jf. ADR 0015, og gaten aktiveres i `xgauntlet`s egen `gauntlet.toml`.

---

## 🚫 Must NOT

- Må **IKKE** introducere nye eksterne parser-crates (`syn`, `tree-sitter`) eller ikke-deterministiske/LLM-baserede heuristikker i `check-architecture`.
- Må **IKKE** omskrive `max_file_lines`-semantikken (rå linjetælling og ADR 0010-ratchets forbliver urørte).
- Må **IKKE** give falske positiver på korte filer (`production_sloc <= max_production_sloc`) eller rene kohæsive filer.
- Må **IKKE** omgå ADR 0010/0015 (eksisterende ratchet-lofter må ikke svækkes uden dokumenteret ADR).
- Må **IKKE** foretage remote publication (`git push`) eller destruktive git-kommandoer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-28: Oprettet draft-opgavepakke for strukturel god-file-detektion som opfølgning på brugerens spørgsmål om `max_file_lines`.
- 2026-11-28: Discover afsluttet, SPEC og ADR 0015 (proposed) udarbejdet til Gate 1-godkendelse.
- 2026-11-28: Gate 1 godkendt af brugeren; ADR 0015 markeret som `accepted`.
- 2026-11-28: Bruger valgte Option B for dogfooding-fund: split de 3 eksisterende multi-klynge filer (`command.rs`, `render.rs`, `checkers.rs`) i rene domæne-moduler uden nye exemptions.
- 2026-11-28: Verificeret gennem fuld gauntlet og forseglet som DONE efter Gate 2-godkendelse.

---

## 🧪 Verifikation

- `cargo test -p xgauntlet-core --test structural_god_file_test --test architecture_gate_test --test architecture_ratchet_test`
- `cargo run -p xgauntlet-cli -- check-architecture`
- `cargo run -p xgauntlet-cli -- check-spec --context`
- `cargo run -p xgauntlet-cli -- verify --task 114 --save`

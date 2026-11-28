---
type: Task Package
title: "Task 114: Deterministisk Strukturel God-File Detektion (SLOC, Fan-Out & AST-Kohæsion)"
description: "Undersøg og design en deterministisk erstatning eller komposit gate for rå max_file_lines, baseret på produktions-SLOC (ekskl. tests/docs), import-fan-out og AST-afledte ansvarsklynger/kohæsion, så LLM-agenter guides til sunde domæne-splits fremfor kunstige linje-splits."
status: draft
intent: enhancement
feature: architecture
spec_ref: "specs/architecture.md"
generated: { by: process:antigravity-task-init, at: "2026-11-28T16:45:00Z" }
tags: [architecture, god-file, cohesion, ast, ratchets, adr]
scope:
  - "tasks/114-structural-god-file-detection.md"
  - "crates/xgauntlet-core/src/features/architecture/checker.rs"
  - "crates/xgauntlet-core/src/features/architecture/boundaries.rs"
  - "crates/xgauntlet-core/src/features/architecture/models.rs"
  - "crates/xgauntlet-core/src/features/config/models.rs"
  - "crates/xgauntlet-core/src/features/config/loader.rs"
  - "specs/architecture.md"
test_refs:
  - "crates/xgauntlet-core/tests/architecture_gate_test.rs"
---

# Task 114: Deterministisk Strukturel God-File Detektion (SLOC, Fan-Out & AST-Kohæsion)

**Status**: `DRAFT`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-28`

---

## 🎯 Formål

Rå `max_file_lines`-grænser fører ofte til Goodhart's Law over for LLM'er (mekaniske splits i `helpers.rs`/`part2.rs`, fjernelse af docstrings/inline-tests eller konstant hævning af ratchet-lofter). Formålet med denne opgave er at designe og implementere en **100 % deterministisk, strukturel god-file-analyse** i `check-architecture`, der adskiller sunde men lange moduler fra ægte god-filer og giver LLM-agenten handlingsorienterede split-signaler:

1. **Produktions-SLOC (ekskl. støj):** Tæl effektiv produktionskode pr. fil ekskl. blanklinjer, kommentarer/docstrings og inline `#[cfg(test)] mod tests`-blokke (testlinjer måles separat, så inline unit tests og god dokumentation aldrig straffes).
2. **Kobling / Fan-out pr. fil (`max_internal_imports` / `max_cross_feature_deps`):** Mål hvor mange forskellige interne moduler/features filen importerer fra; afslører god-filer, der "kender til alt", og fanger kunstige `helpers.rs`-splits.
3. **AST-baseret Kohæsion / Ansvarsklynger (LCOM-komponenter):** Analysér sammenhængen mellem filens egne `struct`/`enum`/`trait`-typer og funktioner/metoder for at detektere flere uafhængige ansvarsklynger i samme fil samt evt. funktionskompleksitet / max indlejringsdybde.
4. **Komposit God-File Gate + ADR:** Kombinér produktions-SLOC og strukturelle koblings-/kohæsionssignaler i en deklarativ konfiguration i `gauntlet.toml` (med bagudkompatibilitet for eksisterende `max_file_lines` og ADR-opdatering under ADR 0010).

---

## 📋 Acceptance Criteria

- [ ] **AC1 (Discover & ADR-afklaring):** Gennemfør `discover`-sparring om præcise tærskelværdier, vægtning (komposit gate vs. advarsel/fejl), håndtering af eksisterende `max_file_lines`-exemptions (ADR 0010) og sprogdækning (Rust AST i første bølge + SLOC/import-analyse).
- [ ] **AC2 (Produktions-SLOC & Fan-Out-metrik):** `architecture`-checker kan deterministisk skelne produktions-SLOC fra kommentarer og `#[cfg(test)]` og måle intern import-fan-out pr. fil.
- [ ] **AC3 (AST-kohæsion & handlingsorienteret diagnostik):** Når en fil overtræder den komposite god-file-gate, rapporterer `check-architecture` konkrete ansvarsklynger og koblede moduler, så en LLM kan splitte langs reelle domænegrænser.
- [ ] **AC4 (Bagudkompatibel `gauntlet.toml`-konfiguration & tests):** Eksisterende `max_file_lines`-opsætninger fungerer uden regression, mens nye felter i `[architecture]` testes isoleret.

---

## 🚫 Must NOT

- Må **IKKE** bruge ikke-deterministiske eller eksterne/LLM-baserede heuristikker i `check-architecture`.
- Må **IKKE** omgå ADR 0010 (eksisterende ratchet-lofter må ikke svækkes uden dokumenteret ADR).
- Må **IKKE** foretage remote publication (`git push`) eller destruktive git-kommandoer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-28: Oprettet draft-opgavepakke for strukturel god-file-detektion som opfølgning på brugerens spørgsmål om `max_file_lines`.

---

## 🧪 Verifikation

- `cargo test -p xgauntlet-core --test architecture_gate_test`
- `cargo run -p xgauntlet-cli -- check-architecture`
- `cargo run -p xgauntlet-cli -- verify --task 114 --save`

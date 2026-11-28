---
type: Architectural Decision Record
title: 'ADR 0015: Deterministic Structural God-File Detection and Cohesion Gates'
status: accepted
tags:
  - architecture
  - adr
  - god-file
  - cohesion
  - sloc
  - fan-out
  - ratchets
generated:
  by: process:antigravity-task-init
  at: '2026-11-28T18:15:00Z'
verified: []
---

# 15. Deterministic Structural God-File Detection and Cohesion Gates

**Status**: `accepted` (Extends ADR 0010 and ADR 0013)  
**Date**: `2026-11-28`  

## Context
Rå linjetalsgrænser (`max_file_lines = 800` jf. ADR 0010) straffer veldokumenterede filer, inline unit tests (`#[cfg(test)]`) og sammenhængende domænemoduler, mens AI-agenter kan omgå grænsen via Goodhart's Law (mekaniske splits i `helpers.rs`/`part2.rs` eller sletning af kommentarer). Omvendt kan en fil under 800 linjer stadig være en god-file med høj kobling eller flere uafhængige ansvarsområder.

Der er derfor behov for en deterministisk, hurtig (zero-dependency, sub-3ms) strukturel analyse på tværs af alle 5 understøttede kodesprog (Rust, TypeScript/JS, Python, Go, Java), som adskiller sunde moduler fra reelle god-filer og giver handlingsorienterede split-forslag.

## Decision

### 1. Zero-Dependency Polyglot Strukturel Analyse
`xgauntlet check-architecture` udvides med en ren Rust-baseret, deterministisk scanner (uden eksterne parser-crates som `syn` eller `tree-sitter`), der giver ensartet funktionalitet på tværs af **Rust, TypeScript/JS, Python, Go og Java**:
- **Produktions-SLOC:** Tæller effektive produktionslinjer ekskl. blanklinjer, linje-/blokkommentarer, Python-docstrings og Rust `#[cfg(test)]`-blokke.
- **Intern Import Fan-Out:** Tæller unikke interne workspace-moduler/-features importeret af filen (ekskl. standardbibliotek og eksterne tredjepartspakker).
- **LCOM4 Kohæsionsklynger:** Beregner sammenhængende komponenter (connected components) mellem filens typer/felter/klasser og funktioner/metoder (blokbaseret for Rust/TS/Go, indrykningsbaseret for Python, klasse-metode/felt-graf for Java).

### 2. Komposit AND-Gate & Bevaret Rå-Linje Sikkerhedsnet
En produktionsfil rapporteres kun som `StructuralGodFileDetected`, når **begge** betingelser er opfyldt:
1. `production_sloc > max_production_sloc` (standard: `400`), **OG**
2. `internal_import_fan_out > max_internal_imports` (standard: `10`) **ELLER** `cohesion_clusters > max_cohesion_clusters` (standard: `3`).

Eksisterende `max_file_lines` (standard: `800`) og `max_test_file_lines` (standard: `1000`) bevares uændret som bagudkompatible rå linjelofter under ADR 0010.

### 3. Eksplicitte ADR-Forankrede God-File Exemptions & Monotone Ratchets
Eksisterende `[[architecture.exemptions]]` med `max_lines` dispenserer **kun** for rå linjelofter og giver **ikke** automatisk frikort for strukturel god-file-detektion. En god-file-dispensation kræver eksplicitte felter i `[[architecture.exemptions]]` med gyldig `accepted` ADR-reference:
- `max_production_sloc`, `max_internal_imports`, `max_cohesion_clusters`, eller `allow_god_file = true`.
- Alle tre numeriske grænser er underlagt monoton ratchet-kontrol jf. ADR 0010 mod baseline-`gauntlet.toml`. Uautoriseret forhøjelse kræver eksplicit ADR-autorisation på formen:
  - `ratchet: <path> sloc <= <ny værdi>`
  - `ratchet: <path> fan_out <= <ny værdi>`
  - `ratchet: <path> clusters <= <ny værdi>`

### 4. Dogfooding-Autorisation for `xgauntlet`
Ved aktivering af den komposite god-file-gate i `gauntlet.toml` autoriseres eksisterende central CLI-dispatcher under denne ADR:
- `crates/xgauntlet-cli/src/main.rs` (central CLI subcommand-dispatcher, allerede linje-undtaget under ADR 0010):
  - `ratchet: crates/xgauntlet-cli/src/main.rs <= 2180`
  - `ratchet: crates/xgauntlet-cli/src/main.rs sloc <= 1800`
  - `ratchet: crates/xgauntlet-cli/src/main.rs fan_out <= 30`
  - `ratchet: crates/xgauntlet-cli/src/main.rs clusters <= 10`

## Consequences
- **Positive**:
  - Eliminerer falske positiver på veldokumenterede filer og moduler med inline unit tests.
  - Giver LLM-agenter præcise domæne-splitsignaler (navngivne ansvarsklynger og koblede interne moduler) fremfor kunstige linje-splits.
  - Ensartet adfærd på tværs af Rust, TypeScript/JS, Python, Go og Java uden nye afhængigheder eller tab af sub-3ms hastighed.
- **Negative / Trade-offs**:
  - Kræver eksplicitte god-file-ratchets i `gauntlet.toml` for legitime centrale dispatchere som `main.rs`.
  - Avancerede Rust-makroer eller meget utraditionel syntaks evalueres konservativt (hellere færre end falsk-positive klynger).

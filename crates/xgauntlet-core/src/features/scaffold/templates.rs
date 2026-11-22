use std::path::Path;

use crate::features::config::default_config_for_stack_and_workspace;
use crate::features::plugin::get_embedded_rules_agents_md;

/// Pair of relative file path and rendered text content for a scaffolded governance file.
pub struct ScaffoldTemplate {
    pub relative_path: &'static str,
    pub content: String,
}

/// Generates all 9 canonical in-repo governance files for the target stack and project name.
pub fn generate_templates(stack: &str, project_name: &str) -> Vec<ScaffoldTemplate> {
    generate_templates_for_workspace(None, stack, project_name)
}

/// Generates all 9 canonical in-repo governance files for the target stack, project name,
/// and optional workspace context (detecting composite project references, etc.).
pub fn generate_templates_for_workspace(
    workspace: Option<&Path>,
    stack: &str,
    project_name: &str,
) -> Vec<ScaffoldTemplate> {
    generate_templates_for_workspace_with_options(workspace, stack, project_name, false)
}

/// Generates all 9 canonical in-repo governance files for the target stack, project name,
/// optional workspace context, and `standalone` mode for `.agents/AGENTS.md`.
pub fn generate_templates_for_workspace_with_options(
    workspace: Option<&Path>,
    stack: &str,
    project_name: &str,
    standalone: bool,
) -> Vec<ScaffoldTemplate> {
    let now = "2026-09-06T18:00:00Z";
    let today = "2026-09-06";

    vec![
        ScaffoldTemplate {
            relative_path: "gauntlet.toml",
            content: render_gauntlet_toml(stack, workspace),
        },
        ScaffoldTemplate {
            relative_path: "CONTEXT.md",
            content: render_context_md(project_name, now),
        },
        ScaffoldTemplate {
            relative_path: "CODING_STANDARDS.md",
            content: render_coding_standards_md(project_name, stack),
        },
        ScaffoldTemplate {
            relative_path: "spec.md",
            content: render_spec_md(project_name, now),
        },
        ScaffoldTemplate {
            relative_path: "tasks/001-bootstrap.md",
            content: render_task_bootstrap_md(project_name, today, now),
        },
        ScaffoldTemplate {
            relative_path: "docs/adr/template.md",
            content: render_adr_template_md(),
        },
        ScaffoldTemplate {
            relative_path: ".agents/AGENTS.md",
            content: render_agents_md(project_name, standalone),
        },
        ScaffoldTemplate {
            relative_path: ".agents/hooks.json",
            content: render_hooks_json(),
        },
        ScaffoldTemplate {
            relative_path: "CLAUDE.md",
            content: render_claude_md(project_name),
        },
    ]
}

fn render_gauntlet_toml(stack: &str, workspace: Option<&Path>) -> String {
    let config = default_config_for_stack_and_workspace(stack, workspace);
    let base_toml = config.render_toml();

    let arch_target = "[architecture]\nmax_file_lines = 800\nmax_test_file_lines = 1000\n";
    let arch_replacement = r#"[architecture]
max_file_lines = 800
max_test_file_lines = 1000

# --- Valgfrit: Feature & Layer Boundary Gates (ADR 0013) ---
# Fjern udkommenteringen herunder for at aktivere deterministisk arkitekturkontrol:
# layers = ["app", "features", "core", "shared"]
# feature_root = "src/features"
# isolate_features = true
# forbid_core_imports = ["iced", "react", "javafx"]
"#;

    if base_toml.contains(arch_target) {
        base_toml.replace(arch_target, arch_replacement)
    } else {
        base_toml
    }
}

fn render_context_md(project_name: &str, timestamp: &str) -> String {
    format!(
        r#"---
type: Knowledge Bundle Index
title: "{project_name} Context & Domain Glossary"
description: "Kernebegreber, arkitekturgrænser og definitioner for {project_name}"
status: stable
generated: {{ by: process:xgauntlet-init, at: "{timestamp}" }}
tags: [glossary, domain-model, ubiquitous-language, okf]
---

# {project_name} Context & Domain Glossary

This document defines the core ubiquitous language for `{project_name}` using Aristotle's formula (*definitio per genus et differentiam*). It captures domain concepts without implementation noise.

---

## 📖 Core Concepts

**Task**:
An executable unit of engineering work, that has bounded acceptance criteria and verifiable completion evidence.
_Avoid_: Ticket, issue, story, workitem.

**Layer**:
A verification step, that executes a specific analysis or testing command within a bounded timeout.
_Avoid_: Stage, phase, check-item.

**Gauntlet**:
A sequential verification pipeline, that executes verification layers with fail-closed semantics and halts on the first mandatory failure.
_Avoid_: Test runner, CI script, harness.

**Canonical Workspace Manifest**:
A deterministic SHA-256 digest, that captures normalized Git-tree/blob OID hashes and raw file contents across in-scope workspace paths.
_Avoid_: Git commit, workspace hash, checksum.

**Verification Report**:
An unsigned data record, that binds verification layer outcomes, diagnostic findings, and task contracts to the workspace manifest digests.
_Avoid_: Proof report, receipt, certification.
"#
    )
}

fn render_coding_standards_md(project_name: &str, stack: &str) -> String {
    format!(
        r#"# Composite Coding Standards: {project_name}

Dette dokument fastlægger de tværgående kodestandarder og håndværksmæssige principper for `{project_name}` (primær stack: `{stack}`).

---

## 🏛️ Transversale Arkitektur- & Kvalitetsinvarianter

1. **Package-by-Feature (Screaming Architecture)**:
   - Al kode organiseres i autonome feature-moduler, der indkapsler forretningslogik, modeller og lokale tests.
   - Undgå flade kataloger med tekniske lag (`models/`, `views/`, `controllers/`).

2. **Test-Driven Development (Red-Green-Refactor)**:
   - Skriv altid fejlede accept- eller enhedstests først (RED).
   - Implementér den minimale kode, der gør testen grøn (GREEN).
   - Refaktorér med bevaret adfærd under fuld testdækning (REFACTOR).

3. **Nul Compiler- & Linter-Advarsler**:
   - Kodebasen skal til enhver tid kompilere og lintes med 0 advarsler under `-D warnings` / tilsvarende flags.

4. **Fejlhåndtering & Fail-Closed**:
   - Håndter alle fejl eksplicit via type-sikre resultater.
   - Slug aldrig exceptions eller fejl uden struktureret rapportering.
"#
    )
}

fn render_spec_md(project_name: &str, timestamp: &str) -> String {
    format!(
        r#"---
type: System Specification
title: Specification - {project_name} Architecture & Capabilities
description: Macro system architecture, philosophy, and invariants for {project_name}
status: active
generated: {{ by: process:xgauntlet-init, at: "{timestamp}" }}
tags: [specification, architecture, invariants]
---

# Specification: {project_name} Architecture & Capabilities

## 🎯 Philosophy & Core Capabilities
1. **Clean Architecture & Autonomous Features**:
   - Autonome feature-moduler med klare ansvarsområder og veldefinerede grænseflader.
2. **Deterministic Verification**:
   - Multi-layer verifikations-pipeline styret af deklarativ konfiguration (`gauntlet.toml`).

## 📐 Architecture & Feature Modules
- `src/features/`: Forretningsdomæner og autonome komponenter.
- `tasks/`: Eksekverbare opgavepakker med acceptkriterier.
- `docs/adr/`: Arkitektoniske beslutningsreferater.

## 🚫 Must NOT (System Invariants)
- Må IKKE introducere skjulte runtime-afhængigheder eller udokumenterede baggrundsprocesser.
- Må IKKE omgå deklarative verifikationslag eller ignorere fejlede tests.
- Må IKKE foretage utilsigtede remote publication kommandoer (`git push`).

## 🧪 Multi-Layer Verification Contracts
- [ ] 100% test pass rate på alle konfigurerede lag.
- [ ] 0 linter- og typechecker-advarsler.
"#
    )
}

fn render_task_bootstrap_md(project_name: &str, today: &str, timestamp: &str) -> String {
    format!(
        r#"---
type: Task Package
title: "Task 001: Project Setup & Baseline Verification Gauntlet"
description: "Initialisere projektstruktur, deklarativ gauntlet konfiguration og køre første grønne verifikationskørsel for {project_name}"
status: active
generated: {{ by: process:xgauntlet-init, at: "{timestamp}" }}
tags: [bootstrap, setup, gauntlet]
scope:
  - "src/**"
test_refs:
  - "tests/**"
---

# Task 001: Project Setup & Baseline Verification Gauntlet

**Status**: `ACTIVE`
**Intent**: `🚀 NEW FEATURE`
**Oprettet**: `{today}`

## 🎯 Formål
Etablere projektets fundament for `{project_name}`, konfigurere `gauntlet.toml`, validere domæne-glossary og sikre at den første verifikationskørsel er 100% grøn.

## 📋 Acceptance Criteria
- [ ] `gauntlet.toml` er konfigureret med de korrekte verifikationslag for projektets stack.
- [ ] `CONTEXT.md` definerer projektets centrale forretnings- og domænebegreber jf. Aristoteles' formel.
- [ ] `spec.md` indeholder overordnede arkitekturprincipper og systeminvarianter.
- [ ] Første verifikationskørsel gennemføres med succes (`xgauntlet verify`).

## 🚫 Must NOT
- Må IKKE introducere udokumenterede afhængigheder eller baggrundsprocesser.
- Må IKKE tillade fejlede tests eller kompilatorfejl i verifikationskørslen.

## 📝 Revisions
- {today}: Oprettet via `xgauntlet init`.

## 🧪 Verifikation
- `xgauntlet check-spec -t 001-bootstrap`
- `xgauntlet check-config`
- `xgauntlet verify --task 001-bootstrap`
"#
    )
}

fn render_adr_template_md() -> String {
    r#"---
type: Architectural Decision Record
title: 'ADR [Number]: [Short Title]'
status: draft
tags: [architecture, adr]
generated:
  by: human:<author>
  at: 'YYYY-MM-DDTHH:MM:SSZ'
verified: []
---

# [ADR Number]. [Short Title]

**Status**: `draft | accepted | deprecated | superseded`  
**Date**: `YYYY-MM-DD`  

## Context
Beskriv baggrunden, problemstillingen, forretningskontekst og de tekniske udfordringer eller begrænsninger, som denne beslutning adresserer.

## Decision
Beskriv den valgte arkitektur- eller designbeslutning, herunder hvilke mønstre, snitflader og invariante regler der indføres.

## Consequences
Beskriv de positive og negative konsekvenser, trade-offs og eventuel teknisk gæld, der følger af denne beslutning.
"#.to_string()
}

fn render_agents_md(project_name: &str, standalone: bool) -> String {
    if !standalone {
        return format!(
            r#"# Agent Guidelines: {project_name}

Dette repository anvender **xGauntlet** til specifikation, TDD-verifikation og evidensforsegling.

- **Globale xGauntlet-regler**: Standard Response HUD Protocol, de 6 suveræne skills (`discover`, `spec`, `tdd`, `review`, `diagnose`, `release`), OKF v0.2 task-struktur, 4-trins Intent-to-Task sparring, Core Development Loop og Lokal TDD Phase Checkpoint Protokol leveres af den globale xGauntlet-plugin i `rules/AGENTS.md` (installeret via `xgauntlet plugin install`).
- **Standalone / Andre Harnesses**: Brug `xgauntlet init --standalone` for at generere en fuld selvstændig `.agents/AGENTS.md` uden global Antigravity-plugin.

## Projektkontekst & Lokale Konventioner
- **Arkitektur & Specifikation**: Se `spec.md`, `CONTEXT.md`, `CODING_STANDARDS.md` og `docs/adr/README.md`.
- **Verifikation**: Kør `xgauntlet verify` før afslutning af opgaver.
"#
        );
    }

    let global_rules = get_embedded_rules_agents_md().trim_start();
    let body = global_rules
        .strip_prefix("# ")
        .and_then(|rest| {
            rest.split_once('\n')
                .map(|(_, after_h1)| after_h1.trim_start_matches(['\r', '\n']))
        })
        .unwrap_or(global_rules);

    format!("# Agent Guidelines: {project_name}\n\n{body}")
}

fn render_hooks_json() -> String {
    let pre_inv_cmd = crate::features::adapters::antigravity::CANONICAL_PRE_INVOCATION_CMD;
    format!(
        r#"{{
  "xgauntlet": {{
    "enabled": true,
    "PreToolUse": [
      {{
        "matcher": ".*",
        "hooks": [
          {{
            "type": "command",
            "command": "xgauntlet hook antigravity",
            "timeout": 30
          }}
        ]
      }}
    ],
    "PreInvocation": [
      {{
        "type": "command",
        "command": "{pre_inv_cmd}"
      }}
    ]
  }}
}}
"#
    )
}

fn render_claude_md(project_name: &str) -> String {
    format!(
        r#"# Claude Code Guidelines: {project_name}

Dette repository anvender xGauntlet til verifikation, specifikationsvalidering og evidensforsegling.

## Sikkerhedsinvarianter
1. Foretag ALDRIG remote git push (`git push`).
2. Kør `xgauntlet verify` før opgaver afsluttes for at forsegle evidens.
3. Respekter `tasks/` acceptkriterier og `CONTEXT.md` domæne-glossary.
"#
    )
}

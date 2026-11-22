# Agent Guidelines: xgauntlet

Dette repository følger **Evidence-First Development & Clean Craftsmanship** metodikken og bruger xGauntlet via **dogfooding**.

- **Globale xGauntlet-regler**: Standard Response HUD Protocol (inkl. `Session:` og `🗺️ [Arch](architecture.md)`), de 6 suveræne skills (`discover`, `spec`, `tdd`, `review`, `diagnose`, `release`), OKF v0.2 task-struktur, 4-trins Intent-to-Task sparring, Core Development Loop og Lokal TDD Phase Checkpoint Protokol (ADR 0003) ligger i [rules/AGENTS.md](.agents/plugins/xgauntlet/rules/AGENTS.md) (`~/.gemini/config/plugins/xgauntlet/rules/AGENTS.md`, synkroniseres med `xgauntlet plugin install`; brug `xgauntlet init --standalone` i miljøer uden global Antigravity-plugin).

## Workspace-struktur & Moduler
- `crates/gauntlet-policy-engine`: Zero-ambient-authority WASM policy-komponent (`wit/gauntlet_policy.wit`).
- `crates/xgauntlet-core`: Package-by-Feature motor under `src/features/` (`adapters`, `architecture`, `checkpoint`, `config`, `diagnostics`, `doctor`, `evidence`, `gauntlet`, `migration`, `plugin`, `policy`, `release`, `scaffold`, `tasks`, `telemetry`, `topology`, `wasm`).
- `crates/xgauntlet-cli`: Native Rust CLI (`xgauntlet`).
- `packages/cli`: Zero-dependency Node.js launcher (`npx xgauntlet`) med Sigstore attestation check.

## Lokale Verifikations- & Checkpoint-kommandoer
- Fuld Gauntlet-verifikation: `cargo run -p xgauntlet-cli -- verify`
- Spec- & glossary-validering: `cargo run -p xgauntlet-cli -- check-spec --context`
- Arkitekturkontrol: `cargo run -p xgauntlet-cli -- check-architecture`
- Lokale phase checkpoints: `cargo run -p xgauntlet-cli -- checkpoint --phase <spec|red|green|refactor|done>`
- Fuld workspace test-suite: `cargo test --workspace`

## Projekt-dokumentation
- Makro-specifikation & invarianter: [spec.md](spec.md) • Feature-specs: [specs/](specs/)
- Domæne-glossary: [CONTEXT.md](CONTEXT.md) • Kodestandarder: [CODING_STANDARDS.md](CODING_STANDARDS.md)
- Arkitekturbeslutninger: [docs/adr/README.md](docs/adr/README.md) • Evidens: [evidence.md](evidence.md)

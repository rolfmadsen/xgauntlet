---
type: Task Package
title: "Task 103: Reduce GitHub Actions Storage and Compute Usage"
description: "Reducer GitHub Actions artifact storage og compute-minutter i xGauntlet via automatisk artifact-cleanup, [profile.release]-optimering, SHA-pinned Rust-cache og Dependabot/PR-matrix-optimering uden at svække attestation eller release-paritet."
status: active
intent: enhancement
generated: { by: process:antigravity-task-init, at: "2026-11-21T16:22:00Z" }
tags: [ci, release, github-actions, billing, storage, cargo, dependabot]
scope:
  - "tasks/103-reduce-github-actions-storage-and-compute.md"
  - ".github/workflows/release.yml"
  - ".github/workflows/ci.yml"
  - ".github/dependabot.yml"
  - "Cargo.toml"
  - "packages/cli/test/workflow_billing.test.js"
  - "crates/xgauntlet-core/tests/workflow_billing_test.rs"
  - "verification-report.json"
  - "evidence.md"
test_refs:
  - "crates/xgauntlet-core/tests/workflow_billing_test.rs"
  - "packages/cli/test/workflow_billing.test.js"
  - "packages/cli/test/attestation.test.js"
  - "packages/cli/test/launcher.test.js"
---

# Task 103: Reduce GitHub Actions Storage and Compute Usage

**Status**: `ACTIVE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-21`

## 🎯 Formål
Nedbringe `xgauntlet`-repositoriets forbrug af **GitHub Actions Storage** (500 MB free-tier kvote på GitHub Free) og **Actions Compute-minutter** i CI/Release-pipelinen ved at fjerne unødig artifact-lagring efter release-publicering, mindske release-binærernes størrelse, indføre SHA-pinned Rust build-caching og begrænse dyre matrix-/Dependabot-kørsler på PR'er — med fuld bevarelse af Sigstore OIDC-attestering og 5-platform release-distribution.

## 📋 Acceptance Criteria
- [ ] **AC1 — Umiddelbar artifact-oprydning & `retention-days: 1` (`release.yml`)**: Alle `actions/upload-artifact`-trin i `.github/workflows/release.yml` har `retention-days: 1` og er SHA-pinned (`@[0-9a-f]{40}`), og et afsluttende `cleanup-artifacts`-job (`needs: [build-binaries, attest-binaries, create-github-release]`, `if: always()`, `permissions: { actions: write }`) sletter workflow-run'ets midlertidige artifacts straks via GitHub REST API.
- [ ] **AC2 — Mindre native release-binære filer (`Cargo.toml`)**: `Cargo.toml` indeholder `[profile.release]` med `strip = "symbols"`, `lto = "thin"` og `codegen-units = 1`, så de 5 cross-platform release-arkiver bliver mindre uden at forringe koldstartshastigheden.
- [ ] **AC3 — SHA-pinned Rust build-caching (`ci.yml`, `release.yml`)**: Rust-jobs i `.github/workflows/ci.yml` og `.github/workflows/release.yml` bruger SHA-pinned `Swatinem/rust-cache` (separat cache-pulje adskilt fra Actions Artifact Storage) for at undgå gentagen from-scratch kompilering af `wasmtime` (`cranelift`) og `tokio`.
- [ ] **AC4 — Matrix- & Dependabot-optimering (`ci.yml`, `dependabot.yml`)**: `.github/workflows/ci.yml` kører fuld 4-OS-matrix (`ubuntu-latest`, `ubuntu-24.04-arm`, `macos-latest`, `windows-latest`) på `push` til `main`, tags (`v*.*.*`) og `workflow_call`, mens `pull_request` nøjes med Linux-runners (`ubuntu-latest`, `ubuntu-24.04-arm`). `.github/dependabot.yml` bruger `groups:` pr. økosystem (`cargo`, `npm`, `github-actions`) for at bundte ugentlige opdateringer.
- [ ] **AC5 — Kontrakt- og regressionsverifikation**: `crates/xgauntlet-core/tests/workflow_billing_test.rs` og `packages/cli/test/workflow_billing.test.js` verificerer AC1–AC4, og `npm test --workspaces`, `cargo test --workspace` samt `cargo run -p xgauntlet-cli -- check-spec -t 103` passerer.

## 🚫 Must NOT
- Må IKKE svække eller omgå Sigstore OIDC-attestering (`actions/attest`, `attest-binaries` permissions, `attestation.bundle`/`attestation.json` eller `EXPECTED_WORKFLOW` i `packages/cli/bin/xgauntlet.js`).
- Må IKKE fjerne nogen af de 5 platform-binære release-targets i `release.yml` eller `ubuntu-24.04-arm` i `ci.yml`.
- Må IKKE bruge u-pinnede GitHub Actions i `release.yml` eller nye cache-steps (alle nye/opdaterede `uses:` skal bruge 40-tegns commit SHA).
- Må IKKE ændre versionsnummeret (`0.16.2`) eller foretage `git push` / `npm publish` (ADR 0003).

## 📝 Revisions
- 2026-11-21: Oprettet opgavepakke i SPEC-fasen efter analyse af GitHub Billing og `.github/workflows/`.

## 🧪 Verifikation
- `cargo run -p xgauntlet-cli -- check-spec -t 103`
- `npm test --workspaces`
- `cargo test --workspace`
- `cargo run -p xgauntlet-cli -- verify`

---
name: sigmaos-docs-wiki-and-security
description: Documentation, GitHub Wiki sync, and lintian-style security hygiene for SigmaOS-LAN-fileshare.
---

# SigmaOS-LAN-fileshare — Docs, Wiki & Security Hygiene Skill

Apply this skill when updating documentation, manifests, or CI/workflow files in `SigmaOS-LAN-fileshare` (inspired by Debian Policy, `lintian`, and `debsums`).

## 1. Present Repo Surfaces

- **Tracked Docs & Manifests:** `README.md`, `STATUS.md`, `wiki/Home.md`, `COMPONENT.toml`, `AGENTS.md`, `LICENSE`, `CHANGELOG.md`, `tools-sigmaos.sh`

## 2. Documentation & Wiki Sync

- Keep `README.md`, `STATUS.md`, and `wiki/Home.md` factual and aligned with actual implemented features and test counts.
- Maintain `GPL-3.0-or-later` in `LICENSE`, `COMPONENT.toml`, and `Cargo.toml` (where present).
- Document cross-repo connections (`tools-sigmaos.sh` and `COMPONENT.toml` `[contract]`) and keep `SigmaOS.wiki` consistent.

## 3. Security & Git Hygiene

- **Zero Hardcoded Secrets:** never commit API keys, tokens, passwords, or private endpoints; read from environment variables or `SigmaOS-secret-manager`.
- **Single `main` Branch:** commit directly to `main` (or merge & delete feature branches after tests pass); rolling-release model (no stale tags/releases).
- **Origin-Leak Audit:** ensure `README.md`, `STATUS.md`, and `wiki/Home.md` contain SigmaOS-native descriptions only.

# Contributing to SigmaOS

Thanks for helping build SigmaOS. This repository contains one SigmaOS
component; see `COMPONENT.toml` for its manifest and `AGENTS.md` for
the rules automated agents must follow.

## Ground rules

- GPL-3.0-or-later. SigmaOS identity only — no references to other
  projects in user-facing code or docs.
- No stubs or demo behavior in shipping paths; label unfinished work
  clearly as experimental.
- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- Secrets live in environment variables or a secret manager — never
  commit keys, tokens, or passwords.

## Before you open a PR

1. Run the build/test commands documented in `AGENTS.md`
   (`cargo build`, `cargo test`, `cargo clippy`, `cargo fmt` for Rust
   crates; `bash -n` for shell components).
2. Tests follow the arrange-act-assert pattern; add coverage for new
   behavior.
3. Keep `COMPONENT.toml`, `README.md`, `CHANGELOG.md`, and
   `tools-sigmaos.sh` in sync with reality.
4. Docs live in the project wiki; keep `docs/` minimal.

## CI gates that must stay green

- `ci` — formatting, clippy with warnings denied, build, and tests.

## Reporting issues

- Bugs: GitHub Issues on this repo.
- Security: private GitHub Security Advisory — see the
  [Security policy](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging/blob/master/Security.md)
  in the wiki.

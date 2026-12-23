---
name: sigmaos-testing-and-verification
description: Isolated autopkgtest-style verification, AAA tests, and safety checks for SigmaOS-LAN-fileshare (Rust).
---

# SigmaOS-LAN-fileshare — Testing & Verification Skill

Apply this skill before finalizing any code, config, or script change in `SigmaOS-LAN-fileshare` (inspired by Debian `autopkgtest`, `piuparts`, and `sbuild` clean-room gates).

## 1. Observed Baseline

- **Language:** `Rust` · **Source Files:** 2 (261 LOC) · **Dedicated Test Files:** 0
- **Rust `#![forbid(unsafe_code)]`:** Enabled

## 2. Test Design Standards (AAA + FIRST)

- Structure every test with explicit **Arrange / Act / Assert** phases and keep tests Fast, Isolated, Repeatable, Self-validating, and Timely (offline, no network).
- Test both happy paths and negative/failure paths: malformed inputs, invalid CLI flags, missing files, permission errors, and boundary values.
- Never add `todo!()`, `unimplemented!()`, or placeholder assertions; every check must execute real implementation code.

## 3. Mandatory Verification Gate

Run on the final tree before committing or reporting pass:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

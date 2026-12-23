---
name: sigmaos-debian-mint-parity
description: Debian trixie and Linux Mint parity rules for SigmaOS-LAN-fileshare (system, Rust).
---

# SigmaOS-LAN-fileshare — Debian & Linux Mint Parity Skill

Apply this skill when aligning `SigmaOS-LAN-fileshare` (`CLI Utilities, Coreutils, Developer Tools & Libraries`) with Debian `trixie` and Linux Mint (`LMDE`/`Wilma`) engineering quality while preserving strict SigmaOS identity.

## 1. Domain Parity Benchmarks (Internal Reference Only)

- **Debian Benchmark:** Debian `coreutils` / `util-linux` / `debianutils` POSIX/SUSv4 flag, exit-code, and manpage discipline
- **Linux Mint Benchmark:** Linux Mint clear human-readable diagnostics, `--help`/`--json` consistency, and safe defaults
- **Contract:** `provides`: none · `depends_on`: none

## 2. Packaging, FHS & Identity Rules

- Stream large inputs with bounded memory, decouple `lib.rs` from `main.rs`, and test invalid flags/pipes.
- Follow Debian Policy / `usrmerge` FHS paths (`/usr/bin`, `/usr/lib`, `/etc/sigmaos`) and support `SOURCE_DATE_EPOCH` for reproducible builds.
- Use `deb822` `.sources` with `signed-by=` keyrings (never `apt-key`) and pin `trixie` (never floating `stable`).
- **SigmaOS Identity Only:** Never emit external distro or upstream project names in shipped code, CLI `--help`/`--version`, UI, `README.md`, `STATUS.md`, or `wiki/Home.md`.
- Keep `COMPONENT.toml` and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.

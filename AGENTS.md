# AGENTS.md

Guidance for AI coding agents working in this fork of dcli (Arch pacman/AUR, Fedora dnf/COPR, Flatpak).

## Build and test

Build locally with Cargo:

```bash
cargo build --release
cargo test --release
```

The binary is `target/release/dcli`. Check `./target/release/dcli --help` (and subcommand `--help`) as the source of truth for commands and flags.

## Plan first, get approval, then implement

Never implement a change without first presenting a plan and receiving explicit approval:

1. **Investigate** the relevant files and understand the current behavior.
2. **Present a plan**: what you will change, which files, the approach, and any trade-offs or open questions.
3. **Wait for approval** before making any edits.
4. Only after approval, implement exactly what was agreed. If the scope changes mid-implementation, stop and get approval for the revised plan.

Do not make speculative changes or drive-by refactors without approval.

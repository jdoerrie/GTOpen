# GTOpen (Jan's fork): notes for Claude

This checkout runs on Jan's Mac mini (Apple Silicon M6, 16 GB, CPU only, no NVIDIA GPU), as the standard user `dev-jan`.

- `AGENTS.md` is the upstream author's own workspace notes (Windows paths, his drives, his research folders). Use it for build/test commands and architecture hints only; ignore its paths, storage rules and research instructions.
- Build: `cargo build --release -p server` (no `--features gpu`). Test: `cargo test --release -p solver`.
- Run: `./target/release/gto-server` (binds 127.0.0.1:3737 only; never bind it to 0.0.0.0). Jan views the UI from his MacBook through `ssh -L 3737:localhost:3737 dev-mini`.
- Scripted use: the HTTP API in `docs/technical_reference.md` (section "API"). Bet sizes are strings like "33 55 100", "2.5x", "a"; `allin_threshold` is a percent (85), not a fraction.
- Poker study spots come from `~/src/poker-study` (its `CLAUDE.md` applies there: prep and review only, never during play). Spot files go to `poker-study/solves/`.
- Git: `origin` = jdoerrie/GTOpen (public fork), `upstream` = MatthewPDingle/GTOpen. Keep Mac-specific changes on branches that could go upstream as PRs; nothing private in this repo.
- RAM: 16 GB total and other users run Chrome; check the server's memory estimate before building big flop trees.

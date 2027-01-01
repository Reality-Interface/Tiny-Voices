# Contributing to Tiny Voices

Thank you for helping build **Tiny Voices** (*Your voice. Your device. Your privacy.*).

## Core Principles

1. **Offline & Privacy First:** No LLMs, no Whisper fallback, no Electron, no Python runtime, no cloud inference, and no telemetry.
2. **Modular Architecture:** Keep business logic inside focused Rust crates (`crates/*`) and keep Svelte UI components lightweight and presentation-focused.
3. **Document Public Interfaces:** Every public Rust module, trait, struct, and method must have clear `///` documentation; keep functions short and single-purpose.
4. **Safety & Privacy:** Isolate `unsafe` FFI/OS calls inside `crates/platform/` behind documented safe abstractions. Never log transcript text.

## Development Workflow

See [docs/build-and-setup.md](docs/build-and-setup.md) for prerequisite installation and build commands.

Before opening a pull request, verify:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run check
npm test
```

## Pull Request Checklist

- [ ] No new dependencies with incompatible licenses (verify against proprietary distribution terms in `THIRD_PARTY_NOTICES.md`)
- [ ] Windows and macOS platform traits stay in sync (`crates/platform/`)
- [ ] Added unit and/or integration tests covering new behavior and edge cases
- [ ] Updated relevant concise documentation in `docs/`

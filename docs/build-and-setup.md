# Build & Developer Setup

## Prerequisites

### Common
- **Rust** `1.85+` (required for `tinyasr` Rust `edition = "2024"`). Install via [rustup.rs](https://rustup.rs) with `clippy` and `rustfmt`.
- **Node.js** `20+` and `npm` `10+`.

### Windows (10 / 11 x64)
- **WebView2 Runtime** (pre-installed on Windows 11; Evergreen Bootstrapper on Windows 10).
- **Option A (Standard):** Visual Studio 2022 Build Tools with **Desktop development with C++** and Windows 10/11 SDK.
- **Option B (Non-Admin Portable MSVC SDK):** LLVM (`clang-cl`, `lld-link`, `llvm-lib`, `llvm-rc`) + `xwin` CRT/WinSDK configured in `%USERPROFILE%\.cargo\config.toml`.

### macOS (Apple Silicon & Intel)
- **Xcode Command Line Tools**: `xcode-select --install`
- **Rust Targets**:
  ```bash
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  ```

## Development & Verification Commands

```bash
# 1. Install frontend dependencies
npm install

# 2. Frontend type-checking, unit/component tests, and production bundle
npm run check
npm test
npm run build

# 3. Rust formatting, strict Clippy lints, and workspace unit/integration tests
cargo fmt --check -p tiny-voices-core -p audio-engine -p speech-engine -p text-processor -p platform -p storage -p model-manager -p benchmark -p tiny-voices -p tiny-voices-tests
cargo clippy --workspace --all-targets --no-deps -- -D warnings
cargo test --workspace

# 4. Run the desktop application in live development mode (with backend info logs)
RUST_LOG=tiny_voices=info npm run tauri dev
```

### One-Command Windows Verification Script

From PowerShell on Windows, run the complete check pipeline (and optionally include release binaries + live TinyASR WAV transcription tests):

```powershell
.\scripts\verify-local.ps1
.\scripts\verify-local.ps1 -IncludeReleaseBuild -TestAssetsDir "path\to\test-assets"
```

## Building Native Release Installers

```bash
# Windows x64 NSIS (.exe) / MSI (.msi) installers
npx tauri build --bundles nsis,msi

# macOS Apple Silicon (.dmg / .app)
npx tauri build --target aarch64-apple-darwin --bundles dmg

# macOS Intel (.dmg / .app)
npx tauri build --target x86_64-apple-darwin --bundles dmg

# macOS Universal binary (.dmg combining arm64 + x86_64)
npx tauri build --target universal-apple-darwin --bundles dmg
```

Release artifacts are written under `target/release/bundle/` (or `target/<triple>/release/bundle/` on targeted macOS builds).

## Build Optimization Profile

Workspace `Cargo.toml` configures release builds for minimal binary footprint and low CPU overhead:
- `opt-level = 3`
- `lto = "thin"`
- `codegen-units = 1`
- `strip = "symbols"`

CPU dispatch in `tinyasr` uses runtime feature detection (SSE2 baseline up to AVX2 / AVX-512 on x86_64; NEON / dotprod / i8mm on ARM64) so baseline CPUs without AVX-512 run cleanly.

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

## Quick Start

```bash
# 1. Install frontend dependencies
npm install

# 2. Run Rust & frontend checks and tests
cargo test --workspace
npm test

# 3. Run the desktop application in development mode
npm run tauri dev

# 4. Build optimized release application and native installers
npm run tauri build
```

## Build Optimization Profile

Workspace `Cargo.toml` configures release builds for minimal binary footprint and low CPU overhead:
- `opt-level = 3`
- `lto = "thin"`
- `codegen-units = 1`
- `strip = "symbols"`

CPU dispatch in `tinyasr` uses runtime feature detection (SSE2 baseline up to AVX2 / AVX-512 on x86_64; NEON / dotprod / i8mm on ARM64) so baseline CPUs without AVX-512 run cleanly.

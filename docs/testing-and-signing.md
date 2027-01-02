# Testing, Benchmarking, and Code Signing

## Test Suites

### Frontend Unit & Component Tests (Vitest)
```bash
npm run check
npm test
npm run build
```

### Rust Unit & Integration Tests
```bash
cargo fmt --check -p tiny-voices-core -p audio-engine -p speech-engine -p text-processor -p platform -p storage -p model-manager -p benchmark -p tiny-voices -p tiny-voices-tests
cargo clippy --workspace --all-targets --no-deps -- -D warnings
cargo test --workspace
```

### End-to-End Speech Recognition & Platform Discovery Verification
To execute the live `tinyasr` + `tinylid` + `silero_vad` + `tinypar` audio integration test against downloaded models and sample WAV audio:

```powershell
$env:TINY_VOICES_TEST_ASSETS = "path\to\test-assets"
cargo test --workspace real_tinyasr_offline_transcription_if_fixtures_present -- --nocapture
```

To verify OS permissions, CPAL microphone enumeration, and catalog loading timing:

```bash
cargo test --workspace platform_permissions_and_audio_discovery_succeed_quickly -- --nocapture
```

### Live Desktop & Auto-Start Verification
1. **Desktop UI & IPC logs:** Run `RUST_LOG=tiny_voices=info npm run tauri dev` (Windows or macOS) and confirm startup logs emit `get_permission_status` and `list_microphones` without blocking Onboarding Step 2 (`Microphone Access` / `System Text Insertion` resolve immediately).
2. **Start at Login (Windows & macOS):** Toggle **Start at login** in **Onboarding Step 4** or **Settings → Performance & System**:
   - **Windows:** Confirms registration with `--autostart` under HKCU `Software\Microsoft\Windows\CurrentVersion\Run` and syncs with Task Manager → Startup apps.
   - **macOS:** Installs the LaunchAgent plist under `~/Library/LaunchAgents/` with `--autostart`.
   - Launching `tiny-voices --autostart` after completing onboarding opens silently in the system tray / menu bar without stealing desktop focus.
3. **Cross-Platform CI Matrix:** [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) runs fast checks (`ubuntu-latest` frontend audit/check/tests/build + `windows-latest` Rust checks) on `dev` pushes, and runs the full cross-platform matrix across `ubuntu-latest`, `windows-latest` (`x86_64`), and `macos-15-intel` (native `x86_64-apple-darwin` tests + cross-compiled `aarch64-apple-darwin` verification, avoiding GitHub free ARM64 runner queue timeouts) on `main`, pull requests, and manual dispatch.

---

## Local Windows Security / Defender Troubleshooting (Developer Machine)

Two separate Windows Defender controls commonly affect local Rust/Tauri development:

1. **Defender Attack Surface Reduction (ASR) rule `01443614-CD74-433A-B99E-2ECDC07BFC25`** (*Block executable files from running unless they meet a prevalence, age, or trusted list criterion*, Event ID `1121`):
   - Blocks newly compiled unsigned `.exe` binaries — including Cargo's intermediate `target\debug\build\...\build_script_build.exe`, `cargo test` harnesses, and `tiny-voices.exe` — with `Access is denied (os error 5)`.
   - Simply signing the final `tiny-voices.exe` does **not** prevent Cargo from blocking `build.rs` helper binaries during compilation.
   - **Recommended fix (Administrator / IT policy):** Exclude your Cargo build artifact directories (`target\` and `src-tauri\target\`) from that ASR rule, or build on a Dev Drive / CI runner.
2. **Controlled Folder Access (Event ID `1124`)**:
   - Windows treats `%USERPROFILE%\Documents`, `Pictures`, `Videos`, and **`Music`** as protected user libraries. Keeping source code inside `Music\Projects\...` causes `rustc`, `lld-link`, `rustfmt`, and `node` writes to trigger Controlled Folder Access audits/blocks.
   - **Recommended fix:** Keep developer repositories outside Windows media libraries (e.g. `C:\Dev\Tiny Voices`), while maintaining **no** exclusions on downloaded user model/audio directories.

Zero threat detections (`Get-MpThreatDetection` empty) exist in Tiny Voices; its source avoids raw low-level keyboard hooks (`WH_KEYBOARD_LL`), privilege escalation, obfuscation, or hidden persistence.

---

## Shipping Globally Without OS Blocks (GitHub Actions CI/CD)

For users worldwide to install and run Tiny Voices seamlessly without macOS Gatekeeper rejections or Windows SmartScreen/ASR warnings, configure signing in **GitHub Repository Secrets** for [`.github/workflows/release.yml`](../.github/workflows/release.yml).

> **Important distinction:** `TAURI_SIGNING_PRIVATE_KEY` only signs Tauri's in-app updater payloads — it does **not** replace Windows Authenticode or Apple Developer ID signatures.
>
> **License & Sponsorship note:** Free code-signing grants from [SignPath Foundation](https://signpath.org/) require an OSI-approved open-source license. Because Tiny Voices uses a proprietary freeware license ([LICENSE](../LICENSE)), releases require **Microsoft Artifact Signing** (~$9.99/mo) on Windows and an **Apple Developer** membership ($99/yr) on macOS. Community sponsorships at [github.com/sponsors/Reality-Interface](https://github.com/sponsors/Reality-Interface) directly fund these signing keys.

### 1. Windows Installers (`.exe` NSIS & `.msi`) — Recommended Methods

| Method | Cost | Setup & Security Model | SmartScreen / Windows Trust |
|---|---|---|---|
| **Option A: Microsoft Artifact Signing** (formerly Trusted Signing) | **$9.99 / mo** (5,000 signatures/mo) | Azure cloud HSM integrated directly into `tauri build` (`AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SIGNING_ACCOUNT`, `AZURE_SIGNING_PROFILE`, plus OIDC or `AZURE_CLIENT_SECRET`); signs inner `tiny-voices.exe` + outer installers | Public Trust Authenticode (individual validation available in US/CA; org validation globally); builds SmartScreen reputation over releases |
| **Option B: Traditional OV / EV Code Signing `.pfx`** | Vendor fee | Encrypted `.pfx` (`WINDOWS_CERTIFICATE_BASE64`, `WINDOWS_CERTIFICATE_PASSWORD`) passed cleanly to `signtool.exe` during `tauri build` | Trusted CA Authenticode; SmartScreen reputation accrues with downloads |
| **Option C: SignPath (Only if OSI Open-Source)** | Free for OSI FOSS | Wired conditionally via `SIGNPATH_ENABLED=true` if project later ships an OSI open-source edition | Trusted publisher (`SignPath Foundation`) |

- **Current-user installer mode (`installMode: currentUser`):** NSIS installs cleanly into user space without triggering UAC Administrator prompts.
- **Note on SmartScreen reputation:** Brand-new certificates (including Artifact Signing and EV certs under modern Microsoft rules) start with zero download prevalence; consistent signing under one identity + shipping via **winget** / **Scoop** manifests builds global SmartScreen trust quickly.

### 2. macOS Bundles (Apple Silicon `aarch64` & Intel `x86_64` `.dmg`) — Required for Public Distribution

Without **Developer ID signing + Apple Notarization**, macOS Gatekeeper blocks downloaded `.dmg` / `.app` bundles on other users' Macs (*"Apple cannot verify..."* or *"is damaged"*).

1. Enroll in the **Apple Developer Program** ($99/year).
2. Create a **Developer ID Application** certificate in Xcode/Keychain Access, export as `.p12`, base64-encode it (`openssl base64 -A -in cert.p12`), and add:
   - `APPLE_CERTIFICATE` (base64 `.p12`)
   - `APPLE_CERTIFICATE_PASSWORD`
   - `APPLE_SIGNING_IDENTITY` (e.g., `Developer ID Application: Your Name (TEAMID)`)
3. Create an **App Store Connect API Key** (`.p8`, recommended over Apple ID passwords for CI):
   - `APPLE_API_KEY` (Key ID)
   - `APPLE_API_ISSUER` (Issuer UUID)
   - `APPLE_API_KEY_P8_BASE64` (base64 contents of `AuthKey_XXXXXX.p8`)
   *(Alternatively, legacy `APPLE_ID`, `APPLE_APP_SPECIFIC_PASSWORD`, `APPLE_TEAM_ID` are also wired in `.github/workflows/release.yml`.)*

The CI pipeline automatically signs each `.app`, generates the `.dmg`, submits it for Apple Notarization, staples the notarization ticket (`xcrun stapler validate`), and publishes SHA-256 checksums (`SHA256SUMS-*.txt`).

### Note When Signing Secrets Are Omitted
Maintainers without signing certificates still build cleanly via GitHub Actions, producing **unsigned/unnotarized** `.exe`, `.msi`, and `.dmg` artifacts accompanied by `SHA256SUMS-*.txt`. End users installing unsigned previews would need explicit OS approval until official signing credentials are configured.

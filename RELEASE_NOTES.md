## Added

🎙️ 100% offline local voice dictation powered by TinyASR INT4 CPU inference, Silero VAD v5/v6, TinyLID spoken-language detection, and optional TinyPar paragraph breaks across 75+ languages and script variants.
🌍 Multilingual desktop interface with 22 UI locales (English default, full German parity, RTL support, and OS system locale auto-detection), Step 1 setup language picker, and a cohesive searchable language dropdown (short badge + full language name, persisted automatically) in both Overview and the floating recording overlay.
🔐 Optional opt-in local loopback integration API (`127.0.0.1`) with rotating 256-bit `tv_...` Bearer API keys, constant-time verification, and cross-origin/DNS-rebinding guards.
🖥️ System-wide dictation for Windows (10/11+ x64) and actively supported macOS (15+ Sequoia / Tahoe 26 / Golden Gate 27+ on Apple Silicon & Intel) with Push-to-Talk, Toggle, Copy-Only, Review-Before-Insert, focus-safe insertion guards, non-activating `240×52` floating overlay, tray/menu-bar controls, silent start-at-login (`--autostart`), and Settings **About** attribution (**Gowtham Sridhar** / **Reality Interface Organization**).
✍️ Deterministic non-LLM text processing (`Raw`, `Clean`, `Custom`), personal dictionary with context biasing, voice snippets with date/time variables, app-specific profiles, developer casing mode, local audio studio (`.wav`, `.mp3`, `.flac`, `.ogg`, `.m4a` → `TXT`/`SRT`/`VTT`/`JSON`), and SHA-256 verified language pack manager.

## Fixed

🚀 Eliminated onboarding Step 2 stalls (*Microphone Access: Checking…*) by registering Tauri backend state before WebView window creation, isolating CPAL microphone enumeration off the UI thread, and providing independent status checks with a manual Refresh button.
🗣️ Fixed mid-recording pauses/freezes when switching spoken languages live: moved cold model loading onto a non-blocking loader thread while draining a 16-second ring buffer, cached up to two active model packs cleanly, throttled overlay/tray OS calls to state transitions only, enabled seamless switching back to `Auto`, locked manual overrides against TinyLID auto-revert, and auto-registered installed pack languages into favorites.
🪟 Fixed high-DPI multi-monitor overlay placement on Windows, non-blocking async shortcut dispatch, Win32 COM apartment cleanup with multi-key microphone privacy checks, and live macOS `AVFoundation` microphone status with `@autoreleasepool` guards.

## Changed

🎨 Updated branding with the rounded pulse app icon (`src-tauri/icons/`) and contrast-safe 16:9 banner, refined monochrome Light/Dark/High-Contrast themes with crisp `v0.1.0` badges, upgraded comfortable default UI typography (`115%` scale, `18 px` transcript) with customizable **Interface Text Size** presets (`100% / 115% / 130% / 145%`) & `95–150%` slider + `14–28 px` transcript sizing, and localized accessible tooltips across controls.
🔒 Hardened dependencies with zero high/critical vulnerabilities: upgraded `rusqlite` (`0.44` / SQLite ≥ 3.54, CVE-2026-119375), `ringbuf` (`0.6`, RUSTSEC-2026-0293), `jiff` (`1.2`, replacing unmaintained `chrono`), `vitest` (`5.1.2`), `jsdom` (`31.3.0`), and streamlined `dev` vs cross-platform `main` CI workflows on Node 24 LTS.

---
💛 Enjoying free, offline dictation with no subscriptions or ads? Help fund our **Apple Developer & Windows code-signing keys** so future installers open with zero OS warnings: [**Sponsor Reality Interface on GitHub**](https://github.com/sponsors/Reality-Interface).

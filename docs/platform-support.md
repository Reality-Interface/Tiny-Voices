# Platform Support & Compatibility Matrix

Tiny Voices targets **Windows** and **macOS** from one shared Rust + Svelte codebase, with platform-specific system integrations isolated inside `crates/platform/`.

## Compatibility Matrix

| Platform | Architecture | Audio Backend | Text Insertion | Status |
|---|---|---|---|---|
| **Windows 11** (22H2 / 24H2+) | x86_64 | WASAPI (`cpal`) | `SendInput` Unicode + Clipboard fallback + UIA guards | Primary target — Local execution currently blocked by Windows Defender ASR (see [Testing & Signing](testing-and-signing.md)) |
| **Windows 10** (1809 / 21H2 / 22H2) | x86_64 | WASAPI (`cpal`) | `SendInput` Unicode + Clipboard fallback + UIA guards | Compatible APIs — Verified target |
| **Windows 11+** | ARM64 (`aarch64-pc-windows-msvc`) | WASAPI (`cpal`) | `SendInput` + UIA | CI / cross-compile target — Hardware testing needed |
| **macOS 13–15+** | Apple Silicon (`aarch64-apple-darwin`) | CoreAudio (`cpal`) | Accessibility + `CGEvent` + `NSPasteboard` | Implemented + macOS CI `.dmg` — Mac hardware test required |
| **macOS 13–15+** | Intel (`x86_64-apple-darwin`) | CoreAudio (`cpal`) | Accessibility + `CGEvent` + `NSPasteboard` | Implemented + macOS CI `.dmg` — Mac hardware test required |

## Windows Native Behavior (10, 11, and Future Releases)

- Uses standard stable Win32 APIs (`GetForegroundWindow`, `GetWindowThreadProcessId`, `QueryFullProcessImageNameW`, `OpenProcessToken` / `GetTokenInformation` elevation check, `SendInput` with `KEYEVENTF_UNICODE` UTF-16 surrogate support) and Windows UI Automation (`IUIAutomation` `IsPassword`) without relying on undocumented OS internals.
- **UIPI & Elevation Guard**: Detects when the foreground window belongs to an elevated process while Tiny Voices runs unprivileged, refusing silent injection and falling back to safe copy/review. Never requests UAC elevation.
- **Focus-Safe Overlay**: Applies `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST` so clicking or showing the widget never steals keyboard focus. Supports multi-monitor work areas and per-monitor DPI scaling.
- **WebView2**: Pre-installed on Windows 11; NSIS/MSI bootstrapper handles Windows 10 systems cleanly.

## macOS Native Behavior (Apple Silicon & Intel)

- Uses `NSWorkspace.sharedWorkspace.frontmostApplication` (bundle ID + localized name + PID) and CoreAudio via CPAL.
- **Permissions**: Declares `NSMicrophoneUsageDescription` in `Info.plist` and hardened runtime audio entitlement in `entitlements.plist`. Checks `AXIsProcessTrusted()` before global insertion and shows guided setup steps if Accessibility is not yet granted.
- **Secure Input Guard**: Checks `IsSecureEventInputEnabled()` and password subrole (`AXSecureTextField`) before attempting keystroke synthesis.
- **Non-Activating Overlay**: Configures the overlay panel with non-activating behavior and `NSWindowCollectionBehavior` flags (`canJoinAllSpaces`, `fullScreenAuxiliary`) so it floats cleanly without activating Tiny Voices.

## Safe Insertion Contract

1. Capture target app identity (`app_id`, `window_title`, `pid`) when dictation starts.
2. Re-verify target app identity and password/elevation status immediately before insertion.
3. If focus changed to a different application or a protected/elevated field is focused, **do not paste**—surface the transcript in Review/Copy-Only mode.
4. For clipboard fallback, snapshot previous text clipboard state and restore it only if clipboard sequence/contents were not modified by a newer user action.
5. **Never** synthesize `Enter` / `Return` after inserting text.

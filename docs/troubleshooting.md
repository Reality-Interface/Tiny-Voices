# Troubleshooting Guide

## Microphone Not Detected or Permission Denied
- **Windows 10/11**: Open *Settings → Privacy & security → Microphone* and ensure desktop apps are allowed to access your microphone. Verify the selected input device is not disabled or captured exclusively by another app, then click **Refresh** in Onboarding Step 2 or Overview.
- **macOS**: Open *System Settings → Privacy & Security → Microphone* and enable **Tiny Voices**. Click **Refresh** (or restart Tiny Voices if previously denied) to update status.
- **Device scan errors:** If a virtual or Bluetooth driver fails or times out, Tiny Voices automatically preserves OS permissions and lets you fall back to **System Default Microphone**.

## Start at Login Not Triggering or Opening Full Window
- Ensure **Start at login** is switched on in **Onboarding Step 4** or **Settings → Performance & System**.
- Tiny Voices synchronizes with Windows Task Manager (*Startup apps*) and macOS (*System Settings → General → Login Items* / `~/Library/LaunchAgents`). Once initial setup finishes, OS login launches Tiny Voices quietly into the system tray / menu bar with `--autostart`.

## Text Not Inserting Into Target Application
- **macOS Accessibility**: System-wide text insertion requires *System Settings → Privacy & Security → Accessibility*. Without it, Tiny Voices falls back to Copy-Only / Review mode.
- **Elevated Windows Apps (Admin terminals, Task Manager)**: Windows UIPI prevents non-elevated apps from sending keystrokes to elevated windows. Tiny Voices intentionally never requests Admin rights; copy from Review mode or History when targeting elevated consoles.
- **Protected Fields**: Password inputs (`IsPassword` / `AXSecureTextField` / macOS Secure Input) are blocked by design.
- **Focus Changed**: If you switch applications before transcription finishes, Tiny Voices preserves the text for manual copy rather than pasting into the wrong window.

## Global Shortcut Registration Fails
- Another application (or OS feature such as Windows Game Bar / PowerToys / macOS Spotlight) already owns that key combination. Rebind the shortcut in **Overview** or **Settings**; Tiny Voices validates conflicts before saving.

## Corrupt or Incompatible Language Pack
- Run **Verify Integrity** in **Language Packs**. Corrupt files or packs whose version exceeds `tinyasr::version()` are automatically rejected before loading; click **Redownload** or import a verified `.tzf` / `.tzf.gz` file offline.

## Windows Security Blocking Local Builds or Downloaded Releases
- **Building locally:** Defender ASR (`01443614-CD74-433A-B99E-2ECDC07BFC25`) blocks newly compiled unsigned `.exe` files (including `build.rs` scripts in `target\`), and keeping source code inside `%USERPROFILE%\Music\...` triggers Controlled Folder Access audits. Keep source checkouts under a dev path like `C:\Dev\Tiny Voices` and ask an Admin to exclude `target\` from ASR, or run CI builds via GitHub Actions. See [Testing, Benchmarking & Signing](testing-and-signing.md).
- **Installing releases:** Ensure official releases are signed via Microsoft Artifact Signing / Authenticode (Windows) and Apple Developer ID + Notarization (macOS), and always verify hashes against `SHA256SUMS-*.txt`.

## High CPU Usage or Slow Transcription
- Enable **Fast Mode** or **Battery Saver** in **Settings → Performance**, or reduce CPU inference threads to match physical cores.
- Ensure at least one language pack and `silero_vad.onnx` are stored on local SSD storage.

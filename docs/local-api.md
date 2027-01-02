# Local Integration API (`127.0.0.1`)

Tiny Voices ships an optional, lightweight HTTP/1.1 integration server in `src-tauri/src/local_api.rs` for trusted local automation tools, IDE extensions, and window-manager shortcuts.

---

## Security Model

- **Disabled by default:** `localApiEnabled` defaults to `false`. Enable it inside **Settings → Local Integration API**.
- **Loopback-only binding:** Binds strictly to IPv4 `127.0.0.1` (default port `48215`), never `0.0.0.0` or external interfaces.
- **Per-install 256-bit Bearer key:** Uses a generated `tv_<64-hex>` token checked in constant time on every route (`401 Unauthorized` if missing or invalid). Rotate keys anytime with **Generate New Key** or `POST /v1/token/rotate`.
- **Anti-CSRF & DNS-rebinding guards:** Rejects requests carrying `Origin` or `Referer` headers and non-loopback `Host` headers (`403 Forbidden`), blocking websites from driving localhost endpoints.
- **Privacy Mode enforcement:** When Privacy Mode is active, `/v1/status` and `/v1/dictation/stop` strip transcript strings from responses.
- **Safe failure on disabled state:** Requests received while disabled return `503 Service Unavailable`.

---

## Endpoints

All routes require:

```http
Authorization: Bearer tv_<your-token>
```

| Method | Path | Request Body | Response / Action |
|---|---|---|---|
| `GET` | `/v1/health` | — | Returns `{ ok, version, offline, privacyMode }`. |
| `GET` | `/v1/status` | — | Returns current `DictationSnapshot` (`state`, `detectedLanguage`, `processedText`, etc.). |
| `GET` | `/v1/languages` | — | Returns `{ installed, manualLanguage, favorites }`. |
| `POST` | `/v1/dictation/start` | — | Starts recording and returns updated snapshot (`409` if already active/unavailable). |
| `POST` | `/v1/dictation/stop` | — | Stops recording, finalizes utterance, and returns snapshot (`409` if not recording). |
| `POST` | `/v1/dictation/cancel` | — | Cancels active dictation without inserting text (`{ cancelled: true }`). |
| `POST` | `/v1/language` | `{ "language": "de" }` or `"auto"` | Switches live session recognition language immediately. |
| `POST` | `/v1/token/rotate` | — | Generates and persists a new Bearer key and emits `settings-updated`. |

### Quick Example (`curl`)

```bash
curl -sS http://127.0.0.1:48215/v1/health \
  -H "Authorization: Bearer tv_your_generated_token"
```

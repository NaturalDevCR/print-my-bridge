# Print My Bridge

Print My Bridge is a desktop print bridge for web applications. It runs a localhost-only HTTP API, authenticates requests with API tokens, stores configuration in SQLite, and sends print jobs to printers available on the host machine.

The app is built with Tauri 2, Vue 3, TypeScript, Rust, Axum, and SQLite.

## Features

- Local printer discovery, default-printer selection, and print job tracking
- Authenticated localhost REST API with token permissions: `print`, `query`, `admin`
- SQLite persistence for settings, tokens, CORS domains, jobs, and audit log
- First-run setup with no default credentials
- Configurable CORS allowlist
- System tray, close-to-tray behavior, single-instance guard, and launch-at-login control
- Auto-update check via `tauri-plugin-updater` when release signing keys and endpoints are configured
- Rotating file logs under the app data directory
- Cross-platform release workflow for macOS, Windows, and Linux bundles

## Document Support

The production print pipeline currently supports:

- `pdf` on macOS/Linux through the platform print backend
- `image`
- `text`
- `raw` printer languages such as ZPL/EPL/ESC-POS

`html` is accepted by the API as a document type, but native HTML-to-PDF output is guarded until a bundled renderer is wired. Tauri/WRY exposes `window.print()`, not cross-platform PDF bytes for backend print jobs, so HTML jobs fail with an explicit renderer-required error instead of pretending to print.

## Requirements

- Node.js 20+ and npm
- Rust 1.77+
- macOS, Windows, or Linux with the platform printer stack configured

Linux build hosts need WebKitGTK and appindicator dependencies. The release workflow installs these for Ubuntu.

## Setup

```bash
npm install
npm run tauri dev
```

Build a production bundle for the current platform:

```bash
npm run tauri build
```

Generated bundles are written under `src-tauri/target/release/bundle/`.

## First Run

1. Launch Print My Bridge.
2. Complete the setup screen to create the first admin token.
3. Configure allowed origins in CORS.
4. Use the token from your web application against the local API.

The HTTP server starts on port `9847` by default and can be changed in Settings.

## API

Primary versioned base URL:

```text
http://localhost:9847/api/v1
```

Legacy `/api/*` aliases are still present for gradual migration. New integrations should use `/api/v1/*`.

All endpoints except `/health` and `/api/v1/auth/validate` require:

```http
Authorization: Bearer YOUR_API_TOKEN
```

### Validate Token

```http
POST /api/v1/auth/validate
Content-Type: application/json

{
  "token": "YOUR_API_TOKEN"
}
```

### List Printers

```http
GET /api/v1/printers
Authorization: Bearer YOUR_API_TOKEN
```

### Submit Print Job

```http
POST /api/v1/print
Authorization: Bearer YOUR_API_TOKEN
Content-Type: application/json

{
  "document": "BASE64_ENCODED_DOCUMENT",
  "documentType": "pdf",
  "printerId": "printer-uuid",
  "options": {
    "copies": 1,
    "orientation": "portrait",
    "paperSize": "A4",
    "color": false,
    "duplex": false
  }
}
```

Supported `documentType` values: `pdf`, `image`, `text`, `raw`, `html`.

### Get Job Status

```http
GET /api/v1/jobs/{jobId}
Authorization: Bearer YOUR_API_TOKEN
```

### Cancel Job

```http
DELETE /api/v1/jobs/{jobId}
Authorization: Bearer YOUR_API_TOKEN
```

### JavaScript Example

```javascript
const apiBase = "http://localhost:9847/api/v1";
const token = "YOUR_API_TOKEN";

async function submitPdf(base64Pdf, printerId) {
  const response = await fetch(`${apiBase}/print`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({
      document: base64Pdf,
      documentType: "pdf",
      printerId,
      options: { copies: 1 },
    }),
  });

  const result = await response.json();
  return result.data.jobId;
}
```

## Settings And Data

Application data is stored in:

- macOS: `~/Library/Application Support/print-my-bridge`
- Windows: `%APPDATA%/print-my-bridge`
- Linux: `~/.local/share/print-my-bridge` or `$XDG_DATA_HOME/print-my-bridge`

Important files:

- `printbridge.db`: SQLite database
- `logs/print-my-bridge.log.YYYY-MM-DD`: rotating application logs

Settings include server port, server auto-start, launch at login, tray behavior, updater checks, log level, job retention, and token expiration defaults.

## Release Builds

The repository includes `.github/workflows/release.yml` for macOS, Windows, and Linux bundles.

Optional release secrets:

- `TAURI_SIGNING_PRIVATE_KEY`
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
- `APPLE_CERTIFICATE`
- `APPLE_CERTIFICATE_PASSWORD`
- `APPLE_SIGNING_IDENTITY`
- `APPLE_ID`
- `APPLE_PASSWORD`
- `APPLE_TEAM_ID`
- `WINDOWS_CERTIFICATE`
- `WINDOWS_CERTIFICATE_PASSWORD`
- `WINDOWS_CERTIFICATE_THUMBPRINT`
- `WINDOWS_TIMESTAMP_URL`

Updater artifacts are created only when `TAURI_SIGNING_PRIVATE_KEY` is configured. Local `npm run tauri build` does not require signing secrets.

## Development

```bash
npm install
npm run dev
npm run build
npm test -- --run
cd src-tauri && cargo check && cargo test
```

Useful source areas:

- `src/pages`: Vue pages
- `src/stores`: Pinia stores
- `src-tauri/src/api.rs`: HTTP API routes
- `src-tauri/src/db`: SQLite repositories and migrations
- `src-tauri/src/printing`: platform print backends

## Security Notes

- The HTTP API binds to `127.0.0.1`.
- Tokens are hashed before storage and are shown only once when created.
- CORS origins should be kept specific and reviewed regularly.
- Audit events are available in the Audit page.

Mobile clients are out of scope for this desktop bridge.

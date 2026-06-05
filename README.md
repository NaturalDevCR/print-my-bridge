# Print My Bridge

A modern, secure desktop application that bridges web applications with local printers through a REST API. Built with Tauri, Vue 3, and Rust, Print My Bridge enables web applications to send print jobs to local printers with full authentication and CORS security.

## 🚀 Features

### Core Capabilities

- **🖨️ Local Printer Management** - Discover, configure, and manage all system printers
- **🔐 Secure API Access** - Token-based authentication with customizable permissions
- **📋 Print Job Queue** - Track and manage print jobs with real-time status updates
- **🌐 CORS Configuration** - Fine-grained control over which origins can access the API
- **📊 Comprehensive Monitoring** - Dashboard with statistics and system status

### API Features

- RESTful HTTP API running on localhost
- Support for PDF, HTML, Image, and Text documents
- Base64 document encoding
- Print job progress tracking
- Token expiration management
- Detailed print job history

### Security

- SHA-256 hashed API tokens
- Token-based authentication
- Configurable CORS policies with wildcard support
- Permission-based access control (print, query, admin)
- Automatic token expiration and cleanup

## 🏗️ Architecture

### Tech Stack

**Frontend:**

- Vue 3 (Composition API with `<script setup>`)
- TypeScript
- Pinia (State Management)
- Vue Router
- TailwindCSS 4
- Heroicons
- Axios

**Backend:**

- Rust
- Tauri 2
- Axum (Web Framework)
- Tokio (Async Runtime)
- Tower HTTP (Middleware)
- Printers crate (System printer access)

### Project Structure

```
print-my-bridge/
├── src/                    # Vue frontend
│   ├── components/        # Reusable UI components
│   ├── pages/            # Application pages
│   ├── stores/           # Pinia state stores
│   ├── types/            # TypeScript type definitions
│   └── utils/            # Utility functions
├── src-tauri/            # Rust backend
│   └── src/
│       ├── api.rs        # HTTP API server (Axum)
│       ├── auth.rs       # Token authentication
│       ├── cors.rs       # CORS management
│       ├── jobs.rs       # Print job handling
│       ├── printers.rs   # Printer management
│       ├── commands.rs   # Tauri commands
│       ├── state.rs      # Application state
│       └── types.rs      # Rust type definitions
└── public/               # Static assets
```

## 📦 Installation

### Prerequisites

- **Node.js** 18+ and npm
- **Rust** 1.70+
- **System Requirements:**
  - macOS 10.15+, Windows 10+, or Linux

### Setup

1. **Clone the repository:**

   ```bash
   git clone https://github.com/yourusername/print-my-bridge.git
   cd print-my-bridge
   ```

2. **Install dependencies:**

   ```bash
   npm install
   ```

3. **Run in development mode:**

   ```bash
   npm run tauri dev
   ```

4. **Build for production:**
   ```bash
   npm run tauri build
   ```

The application will be available in `src-tauri/target/release/`.

## 🎯 Usage

### First Run

1. Launch Print My Bridge
2. The HTTP server starts automatically on port `9847` (configurable in Settings)
3. Create your first API token in the **Tokens** page
4. Configure allowed origins in the **CORS** page

### Managing Printers

Navigate to **Printers** to:

- View all available system printers
- Set a default printer
- Test printer connectivity
- View printer capabilities (color, duplex, paper sizes)

### Creating API Tokens

1. Go to **Tokens** page
2. Click "Create Token"
3. Configure:
   - **Name**: Descriptive name for the token
   - **Permissions**: Select `print`, `query`, or `admin`
   - **Expiration**: Set expiration date or choose "Never expires"
4. **Important**: Copy the token immediately - it won't be shown again!

### Configuring CORS

1. Navigate to **CORS Configuration**
2. Add allowed origins:
   - Exact domain: `example.com`
   - Subdomain wildcard: `*.example.com`
   - Full origin: `https://app.example.com`
   - Development: `localhost:3000`
3. Test origins using the "Test Origin" button

## 🔌 API Reference

### Base URL

```
http://localhost:9847
```

### Authentication

All API requests (except `/health` and `/api/auth/validate`) require a Bearer token:

```http
Authorization: Bearer YOUR_API_TOKEN
```

### Endpoints

#### Health Check

```http
GET /health
```

No authentication required. Returns server status.

#### Validate Token

```http
POST /api/auth/validate
Content-Type: application/json

{
  "token": "YOUR_API_TOKEN"
}
```

Returns token validity and permissions.

**Response:**

```json
{
  "success": true,
  "data": {
    "valid": true,
    "permissions": ["print", "query"],
    "expires_at": "2025-12-31T23:59:59Z"
  }
}
```

#### List Printers

```http
GET /api/printers
Authorization: Bearer YOUR_API_TOKEN
```

Returns available printers.

**Response:**

```json
{
  "success": true,
  "data": {
    "printers": [
      {
        "id": "printer-uuid",
        "name": "HP LaserJet",
        "status": "online",
        "is_default": true,
        "capabilities": {
          "color": false,
          "duplex": true,
          "paperSizes": ["A4", "Letter"]
        }
      }
    ]
  }
}
```

#### Submit Print Job

```http
POST /api/print
Authorization: Bearer YOUR_API_TOKEN
Content-Type: application/json

{
  "document": "BASE64_ENCODED_DOCUMENT",
  "document_type": "pdf",
  "printer_id": "printer-uuid",
  "options": {
    "copies": 1,
    "orientation": "portrait",
    "color": false,
    "duplex": false
  }
}
```

**Document Types**: `pdf`, `html`, `image`, `text`

**Response:**

```json
{
  "success": true,
  "data": {
    "job_id": "job-uuid",
    "status": "queued",
    "created_at": "2025-01-15T10:30:00Z"
  }
}
```

#### Get Job Status

```http
GET /api/jobs/{job_id}
Authorization: Bearer YOUR_API_TOKEN
```

**Response:**

```json
{
  "success": true,
  "data": {
    "job_id": "job-uuid",
    "status": "completed",
    "progress": 100,
    "created_at": "2025-01-15T10:30:00Z",
    "completed_at": "2025-01-15T10:31:00Z"
  }
}
```

**Job Statuses**: `queued`, `printing`, `completed`, `failed`, `cancelled`

#### Cancel Print Job

```http
DELETE /api/jobs/{job_id}
Authorization: Bearer YOUR_API_TOKEN
```

### Example: Printing from JavaScript

```javascript
const apiToken = "your_api_token_here";
const apiBase = "http://localhost:9847";

// Convert document to base64
async function printDocument(pdfBlob, printerName) {
  // Get printers
  const printersResponse = await fetch(`${apiBase}/api/printers`, {
    headers: {
      Authorization: `Bearer ${apiToken}`,
    },
  });
  const { data } = await printersResponse.json();

  // Find printer
  const printer = data.printers.find((p) => p.name === printerName);

  // Convert blob to base64
  const reader = new FileReader();
  const base64Promise = new Promise((resolve) => {
    reader.onloadend = () => resolve(reader.result.split(",")[1]);
  });
  reader.readAsDataURL(pdfBlob);
  const base64Document = await base64Promise;

  // Submit print job
  const printResponse = await fetch(`${apiBase}/api/print`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${apiToken}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({
      document: base64Document,
      document_type: "pdf",
      printer_id: printer.id,
      options: {
        copies: 1,
        orientation: "portrait",
      },
    }),
  });

  const result = await printResponse.json();
  console.log("Print job created:", result.data.job_id);

  return result.data.job_id;
}
```

## ⚙️ Configuration

### Settings

Access via **Settings** page:

| Setting           | Description               | Default  |
| ----------------- | ------------------------- | -------- |
| Server Port       | HTTP API port             | 9847     |
| Auto Start Server | Start server on launch    | true     |
| Enable Logging    | Application logging       | true     |
| Log Level         | Verbosity level           | info     |
| Minimize to Tray  | Minimize instead of close | true     |
| Check for Updates | Auto-update check         | true     |
| Max Job History   | Maximum stored jobs       | 100      |
| Token Expiration  | Default token lifetime    | 365 days |

### Data Storage

Application data is stored in:

- **macOS**: `~/Library/Application Support/com.naturaldevcr.print-my-bridge`
- **Windows**: `%APPDATA%/com.naturaldevcr.print-my-bridge`
- **Linux**: `~/.config/com.naturaldevcr.print-my-bridge`

### Export/Import Configuration

Use the **Settings** page to:

- Export configuration (tokens, CORS, settings) as JSON
- Import configuration from another instance
- Reset to factory defaults

## 🛠️ Development

### Running in Development

```bash
# Start frontend dev server and Tauri app
npm run tauri dev

# Frontend only (Vite dev server)
npm run dev

# Type checking
npm run build  # Includes vue-tsc --noEmit
```

### Project Commands

```bash
# Install dependencies
npm install

# Build frontend
npm run build

# Preview production build
npm run preview

# Build Tauri app (production)
npm run tauri build

# Rust checks
cd src-tauri
cargo check      # Type checking
cargo clippy     # Linting
cargo test       # Run tests
```

### Code Quality

The project uses:

- **TypeScript** for type safety
- **ESLint** for JavaScript/TypeScript linting
- **Clippy** for Rust linting
- **Prettier** for code formatting

### Adding New Features

1. **Frontend Feature:**

   - Add page in `src/pages/`
   - Create store in `src/stores/` if needed
   - Update router in `src/main.ts`
   - Add navigation in `src/components/Sidebar.vue`

2. **Backend Feature:**
   - Add logic in appropriate module (`src-tauri/src/`)
   - Expose Tauri command in `commands.rs`
   - Register in `main.rs` invoke handler
   - Add API endpoint in `api.rs` if needed

## 📝 Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/)
- Extensions:
  - [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar)
  - [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
  - [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
  - [Tailwind CSS IntelliSense](https://marketplace.visualstudio.com/items?itemName=bradlc.vscode-tailwindcss)

## 🔒 Security Best Practices

1. **Token Management:**

   - Rotate tokens regularly
   - Use shortest possible expiration times
   - Never commit tokens to version control
   - Store tokens securely in your applications

2. **CORS Configuration:**

   - Only allow trusted domains
   - Use specific origins instead of wildcards when possible
   - Regularly audit allowed origins
   - Remove unused domains

3. **Network Security:**
   - The API binds to `127.0.0.1` (localhost only)
   - Cannot be accessed from network by default
   - Use HTTPS reverse proxy if network access needed

## 🐛 Troubleshooting

### Server Won't Start

- Check if port is already in use
- Try changing port in Settings
- Check firewall settings
- Review logs in the application

### Printer Not Found

- Ensure printer is installed and drivers are up to date
- Check printer status in system settings
- Refresh printer list in the Printers page
- Try setting printer as default in system

### CORS Errors

- Verify origin is in allowed list
- Check origin format (include protocol: `https://`)
- Test origin using "Test Origin" button
- Ensure domain is active

### Print Job Fails

- Verify printer is online
- Check document format is supported
- Ensure base64 encoding is correct
- Review error message in Jobs page

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🤝 Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📧 Support

For issues and questions:

- Open an issue on GitHub
- Check existing documentation
- Review API examples

## 🙏 Acknowledgments

- Built with [Tauri](https://tauri.app/)
- UI powered by [Vue 3](https://vuejs.org/)
- Styled with [Tailwind CSS](https://tailwindcss.com/)
- Icons from [Heroicons](https://heroicons.com/)

---

**Version:** 0.1.0  
**Author:** Natural Dev CR  
**Website:** [https://naturaldevcr.com](https://naturaldevcr.com)

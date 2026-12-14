# OmniVid Rust

Independent Rust-first rewrite of [OmniVid](https://github.com/RohitRam9701/v0-video-platform-aggregation). The original application remains untouched as the feature and design reference.

## Run locally

Install Rust stable and PostgreSQL, set `DATABASE_URL`, then:

```powershell
cargo run
```

Open http://localhost:3000 for the current integration shell, or http://localhost:3000/rust-ui/ for the Rust + Leptos interface.

Or start the full local stack with Docker:

```powershell
docker compose up --build
```

The Compose database password is for local development only. Set `POSTGRES_PASSWORD` before using this setup beyond a local machine. The image build compiles the server and the Leptos WebAssembly UI.

## Current implementation

- Axum HTTP server and Tokio asynchronous execution.
- reqwest + rustls outbound provider client.
- Original country directory: 195 countries, 195 country mappings and 47 platform metadata entries.
- Original 26 built-in categories with subcategories, topics and sub-related terms.
- Unified media contract, source-level status/error isolation and relevance ranking.
- Initial adapters: YouTube, Dailymotion, Reddit, PeerTube, Internet Archive and Vimeo.
- Responsive discovery UI with feed filters, cross-provider search, category navigation, platform directory and embed/external playback.
- PostgreSQL schema for accounts, sessions, profiles, provider settings, custom categories/sections, channels, library, uploads, storage configuration and Adult Mode state.
- Argon2 password hashing, SHA-256 session-token hashes, HttpOnly session cookies and XChaCha20-Poly1305 credential encryption primitives.

## UI and API

The Leptos 0.8 + WebAssembly UI is built from `ui/` with Trunk and served at `/rust-ui/`. The integration shell at `/` remains available while UI feature parity is developed. The Leptos screen uses the same Axum APIs and PostgreSQL-backed account/profile session as the shell.

## API

- `GET /api/health`
- `GET /api/countries`
- `GET /api/platforms/{country_code}`
- `GET /api/categories`
- `GET /api/providers`
- `GET /api/feed?filter=trending&country=WORLD`
- `POST /api/feed`
- `GET /api/search?q=rust&country=WORLD`
- `POST /api/search`
- `POST /api/auth/register`
- `POST /api/auth/login`
- `POST /api/auth/logout`
- `GET /api/me`
- `POST /api/profiles`
- `DELETE /api/profiles/{id}`
- `PUT /api/profiles/{id}/pin`
- `POST /api/profiles/{id}/unlock`
- `GET /api/profiles/{id}/categories`
- `POST /api/profiles/{id}/categories`
- `PUT /api/profiles/{id}/categories/{category_id}`
- `DELETE /api/profiles/{id}/categories/{category_id}`
- `GET /api/profiles/{id}/providers`
- `PUT /api/profiles/{id}/providers/{provider_id}`
- `GET /api/profiles/{id}/library`
- `POST /api/profiles/{id}/library`
- `POST /api/profiles/{id}/adult-mode`
- `POST /api/profiles/{id}/adult-mode/unlock`
- `DELETE /api/profiles/{id}/adult-mode`
- `DELETE /api/profiles/{id}/library/{entry_id}`

Account endpoints require `DATABASE_URL`. Migrations run automatically on startup when a database URL is configured. Provider credentials are not committed; see `.env.example`.

For profile-scoped provider credentials, configure `OMNIVID_CREDENTIALS_KEY` as 64 hexadecimal characters representing 32 random bytes (generate with `openssl rand -hex 32`). Credentials are encrypted with XChaCha20-Poly1305 before storage and never returned by the settings API. Configure `OMNIVID_COOKIE_SECURE=true` behind HTTPS. Profile PIN unlocks and Adult Mode unlocks are scoped to the authenticated session and expire after 15 minutes. Adult Mode age eligibility is based on a self-declared date of birth, not independent identity verification.

## Port status

This is an active rewrite, not yet a feature-complete clone. Provider integrations and account foundations are underway; the complete Leptos UI, all provider adapters, full profile/library mutations, native uploads/storage backends, discovery assistant, Adult Mode and desktop app remain on the migration ledger.

See [MIGRATION.md](MIGRATION.md) and [BENCHMARKS.md](BENCHMARKS.md).

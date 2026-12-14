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
- Thirteen registered video providers: YouTube, Dailymotion, PeerTube, Vimeo, Internet Archive, Twitch, Reddit, Odysee, Bilibili, Niconico, TikTok, Instagram Reels and X.
- Provider-specific search/feed support, required credential metadata, per-provider failure isolation, country restrictions and source status reporting. Several integrations use unofficial public endpoints and are best-effort, especially TikTok and Instagram.
- Initial feed coverage includes YouTube (trending, latest, popular, Shorts-filtered and live), Dailymotion, PeerTube (including live), Vimeo, Internet Archive, Reddit (including Shorts), Odysee, Niconico, TikTok, Instagram Reels, X latest videos, Twitch live streams and Bilibili trending. Provider search is implemented separately where the source supports it.
- Leptos UI at `/rust-ui/` with cross-provider discovery, search, country/global platform directory, saved/watch-later/history/liked/playlist views, account and profile management, profile PIN controls, provider settings, custom category/section/channel/platform editors, and Adult Mode setup and management.
- PostgreSQL-backed accounts, sessions, family profiles, encrypted profile-scoped provider credentials, custom categories/sections/platforms, normal/adult channels, saved/watch-later/history/liked entries and playlists, and isolated Adult Mode settings.
- Adult Mode catalogue imports 99 listed sites, 7 category groups and scraper adapters for the 11 source entries marked as video providers.
- Argon2 password hashing, SHA-256 session-token hashes, HttpOnly session cookies and XChaCha20-Poly1305 credential encryption primitives.

## UI and API

The Leptos 0.8 + WebAssembly UI is built from `ui/` with Trunk and served at `/rust-ui/`. The integration shell at `/` remains available while UI feature parity is developed. The Leptos screen uses the same Axum APIs and PostgreSQL-backed account/profile session as the shell.

## API

- `GET /api/health`
- `GET /api/countries`
- `GET /api/platforms` (global platform directory)
- `GET /api/platforms/{country_code}`
- `GET /api/categories`
- `GET /api/providers`
- `GET /api/status?mode=adult`
- `POST /api/test-connection` (Vimeo token test)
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
- `GET /api/profiles/{id}/channels?mode=normal`
- `POST /api/profiles/{id}/channels`
- `PUT /api/profiles/{id}/channels/active`
- `PUT /api/profiles/{profile_id}/channels/{channel_id}`
- `DELETE /api/profiles/{profile_id}/channels/{channel_id}`
- `GET /api/profiles/{id}/platforms`
- `POST /api/profiles/{id}/platforms`
- `PUT /api/profiles/{profile_id}/platforms/{platform_id}`
- `DELETE /api/profiles/{profile_id}/platforms/{platform_id}`
- `PUT /api/profiles/{id}/pin`
- `POST /api/profiles/{id}/unlock`
- `GET /api/profiles/{id}/categories`
- `POST /api/profiles/{id}/categories`
- `PUT /api/profiles/{id}/categories/{category_id}`
- `DELETE /api/profiles/{id}/categories/{category_id}`
- `GET /api/profiles/{id}/sections`
- `POST /api/profiles/{id}/sections`
- `PUT /api/profiles/{profile_id}/sections/{section_id}`
- `DELETE /api/profiles/{profile_id}/sections/{section_id}`
- `GET /api/profiles/{id}/providers`
- `PUT /api/profiles/{id}/providers/{provider_id}`
- `GET /api/profiles/{id}/library`
- `POST /api/profiles/{id}/library` (includes validated `clip` entries with source video and start/end time metadata)
- `POST /api/profiles/{id}/adult-mode`
- `POST /api/profiles/{id}/adult-mode/unlock`
- `GET /api/profiles/{id}/adult-mode`
- `POST /api/profiles/{id}/adult-mode/re-enable`
- `GET /api/adult/sites`
- `GET /api/adult/categories`
- `POST /api/adult/feed`
- `POST /api/adult/search`
- `DELETE /api/profiles/{id}/adult-mode`
- `DELETE /api/profiles/{id}/adult-mode/data`
- `DELETE /api/profiles/{id}/library/{entry_id}`

Account endpoints require `DATABASE_URL`. Migrations run automatically on startup when a database URL is configured. Provider credentials are not committed; see `.env.example`.

For profile-scoped provider credentials, configure `OMNIVID_CREDENTIALS_KEY` as 64 hexadecimal characters representing 32 random bytes (generate with `openssl rand -hex 32`). Credentials are encrypted with XChaCha20-Poly1305 before storage and never returned by the settings API. Configure `OMNIVID_COOKIE_SECURE=true` behind HTTPS. Profile PIN unlocks are scoped to the authenticated session and expire after 15 minutes. Adult Mode unlocks are separately scoped and expire after 30 minutes. Five failed profile PIN attempts trigger a 15-minute lockout; Adult Mode uses its own shorter lockout. Adult Mode age eligibility is based on a self-declared date of birth, not independent identity verification.

## Port status

This is an active rewrite, not yet a feature-complete clone. The Rust API and Leptos UI cover the core discovery, directory, profile, provider-settings, channel, section, category and Adult Mode flows. Remaining work includes provider endpoint reliability/parity tests, test-connection coverage beyond Vimeo, native video upload and storage adapters, clip creation/browsing UI, AI discovery/customization, broader mobile/accessibility testing, and desktop support. The Rust UI is still served separately at `/rust-ui/`; the integration shell remains at `/` until parity is sufficient to switch the default route.

See [MIGRATION.md](MIGRATION.md) and [BENCHMARKS.md](BENCHMARKS.md).

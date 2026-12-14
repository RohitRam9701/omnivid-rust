# OmniVid Rust

Independent Rust-first rewrite of [OmniVid](https://github.com/RohitRam9701/v0-video-platform-aggregation). The original application is preserved as the feature and design reference.

## Run

Install Rust stable, then:

```powershell
cargo run
```

Open http://localhost:3000. Health: http://localhost:3000/api/health

## Current Rust foundation

- Axum HTTP server and Tokio concurrency.
- reqwest with rustls for provider requests.
- Country catalogue and country-to-platform mapping.
- Unified media model and relevance ranking.
- Concurrent provider execution with per-provider status and timeout isolation.
- Initial YouTube, Dailymotion, Reddit, PeerTube, Internet Archive and Vimeo adapters.
- Provider API keys can be supplied in profile-scoped POST bodies or environment variables.
- Responsive directory/feed/search interface.

## API

- `GET /api/health`
- `GET /api/countries`
- `GET /api/platforms/{country_code}`
- `GET /api/providers`
- `GET /api/feed?filter=trending&country=WORLD`
- `POST /api/feed` with `filter`, `country`, `keys`, `disabledProviders`
- `GET /api/search?q=rust&country=WORLD`
- `POST /api/search` with `q`, `country`, `keys`, `disabledProviders`

The provider response reports `ok`, `empty`, `no-key`, `unsupported` or `error` per source. A successful HTTP response does not imply every upstream provider succeeded.

## Credentials

Do not commit real credentials. Use environment variables or the profile settings in the app. See `.env.example`.

See [MIGRATION.md](MIGRATION.md) for the full feature-parity ledger and [BENCHMARKS.md](BENCHMARKS.md) for the comparison protocol.

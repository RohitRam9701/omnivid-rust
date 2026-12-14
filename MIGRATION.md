# OmniVid Rust: full port ledger

Source of truth: [original OmniVid repository](https://github.com/RohitRam9701/v0-video-platform-aggregation), pinned at `a3e237faf6b7c579010c214b0cbc021b21fe3133`.

This repository is an independent rewrite. The original remains unchanged. A feature is marked complete only after implementation and an equivalent acceptance test exist.

## Target architecture

- Rust stable for application and domain logic.
- Axum + Tokio for HTTP routing, concurrency and middleware.
- reqwest + rustls for outbound provider APIs.
- Serde for API and provider data contracts.
- PostgreSQL + SQLx for accounts, profiles, settings, library and upload metadata.
- Leptos for the Rust-first reactive web UI; HTML/CSS and browser APIs remain web standards.
- Object storage through pluggable Local, WebDAV and Telegram backends.
- Tauri desktop shell after web feature parity.
- Provider integrations remain independent adapters with per-provider credentials and honest source status.

## Port ledger

| Original capability | Rust implementation | Status |
|---|---|---|
| 195-country catalogue | Imported JSON + Rust model | Implemented |
| Country platform directory | Imported mapping and metadata | Implemented, initial UI |
| Unified media model | `domain::media` | Implemented |
| Provider fan-out and per-source status | Tokio concurrent adapter runner | Initial implementation |
| Unified search and ranking | Rust tokenizer, metadata score and stable ordering | Initial implementation |
| YouTube | Data API search and popular feed | Initial adapter |
| Dailymotion | Public video API search and feeds | Initial adapter |
| Reddit | Public JSON search and video feed | Initial adapter |
| PeerTube | Multi-instance search and feeds | Initial adapter |
| Internet Archive | Advanced Search API and embed URLs | Initial adapter |
| Vimeo | Token-authenticated search | Initial adapter |
| Twitch | OAuth + live streams | Pending |
| Bilibili, Niconico, Odysee, TikTok, Instagram, X | Provider adapters | Pending |
| Country-aware filtering and languages | Country/provider rules | Pending full parity |
| Unified player, provider-specific embeds and fallbacks | Browser player component | Pending |
| 26 built-in category taxonomy and custom taxonomy | Rust domain + persistence | Pending |
| Account and family profiles, PIN and child restrictions | PostgreSQL + authorization | Pending |
| Per-profile provider keys and enable/disable controls | Encrypted credential storage | Pending |
| Shared per-profile library | PostgreSQL | Pending |
| Custom sections and channels | PostgreSQL | Pending |
| Native uploads, metadata, captions, comments and likes | Streaming upload + storage providers | Pending |
| Local / Telegram Bot / Telegram MTProto / WebDAV storage | Storage trait implementations | Pending |
| AI customization assistant | Rule engine / optional model adapter | Pending |
| Discovery agent | Tool-driven discovery service | Pending |
| Adult Mode | Isolated 18+ feature set with PIN gate | Pending; must remain separate |
| Desktop app | Tauri | Later milestone |
| Security, privacy and operational controls | Security review and tests | Ongoing |

## Porting rules

1. Match source behavior before redesigning.
2. Do not silently change source/provider availability or report mock results as live.
3. Provider errors are isolated; one provider failure must not fail the whole feed.
4. API keys are never returned in status responses or logged.
5. Never forward user cookies to provider websites.
6. Embeds must respect provider policy. Do not bypass X-Frame-Options or CSP by proxying arbitrary sites.
7. Adult content stays isolated from normal search, feeds and library.
8. Profile restrictions must be enforced by the service layer, not only by UI.
9. Keep provider contracts and storage interfaces replaceable.
10. Performance claims require repeatable release-build benchmarks against the original app.

## Benchmark protocol

Same machine, OS, browser, viewport, network, provider credentials, country, query and result count. Compare release builds, cold and warm cache separately, at least 10 repetitions. Report median, p95/p99, CPU, peak/steady RAM, transferred bytes, JS/WASM size, result quality, provider failure behavior and feature parity.

# OmniVid Rust: full port ledger

Reference: [original OmniVid](https://github.com/RohitRam9701/v0-video-platform-aggregation), pinned at `a3e237faf6b7c579010c214b0cbc021b21fe3133`.

## Target architecture
- Rust stable for domain and application logic.
- Axum + Tokio for HTTP, concurrent source fan-out and middleware.
- reqwest + rustls for outbound APIs.
- Serde for data contracts.
- PostgreSQL + SQLx for persistent accounts, profiles, library and metadata.
- Leptos for the Rust-first reactive UI; HTML/CSS and browser APIs remain web standards.
- Storage adapters: Local, WebDAV, Telegram Bot and Telegram MTProto.
- Tauri desktop shell after web parity.

## Port ledger

| Original feature | Rust port status |
|---|---|
| 195-country catalogue | Imported |
| 195 country-to-platform mappings | Imported |
| Platform metadata and official destinations | 47 records imported |
| Axum HTTP API and health | Implemented |
| Unified media contract | Implemented |
| Concurrent provider fan-out and per-source error isolation | Initial implementation |
| Unified relevance ranking | Initial implementation |
| YouTube search, trending, latest, popular, Shorts-filtered and live feeds | Initial implementation |
| Dailymotion search and trending/latest/popular | Initial implementation |
| Reddit public JSON search and video feeds | Initial implementation |
| PeerTube multi-instance search and feeds | Initial implementation |
| Internet Archive search and feeds | Initial implementation |
| Vimeo search and trending/latest/popular feeds | Initial implementation |
| Twitch live streams (OAuth client credentials) | Initial implementation |
| Bilibili search and trending | Initial implementation |
| Niconico, Odysee, TikTok, Instagram Reels and X | Initial adapters implemented; external endpoint reliability and parity tests pending |
| Provider test-connection and full settings parity | Pending |
| Country-aware provider availability, language/subreddit/archive mapping | Initial source-compatible restrictions and mappings imported; only selected countries have explicit language/subreddit/archive overrides |
| Unified player and provider-specific fallbacks | Basic embed/external player implemented; hidden-browser proxy intentionally not ported because arbitrary URL proxying introduces SSRF and security risks |
| Original 26-category taxonomy and topic/sub-related-term model | Imported and exposed in Leptos UI |
| Custom profile category CRUD | Initial implementation; category editor UI pending |
| Account registration, login, sessions, profile creation, owner protection and profile PIN APIs | Initial implementation |
| Per-profile encrypted provider credentials and provider enable/disable controls | Initial implementation |
| Per-profile saved-video library API and UI | Initial implementation; other entry types pending |
| Custom category CRUD API | Initial implementation; category editor UI pending |
| Custom section CRUD API | Initial implementation; UI and channels pending |
| Upload pipeline, captions, comments and likes | Pending |
| Local / Telegram / WebDAV storage adapters | Pending |
| AI customization and discovery agent | Pending |
| Isolated Adult Mode setup, PIN lockout, session-scoped 15-minute unlock and adult library access checks | Initial API implementation; UI and independent age verification pending |
| Leptos 0.8 + WASM discovery UI | Initial parallel UI at `/rust-ui/`; feed/search, categories, directory, saved videos and Adult Mode browsing exist; full feature parity and shell replacement pending |
| Tauri desktop app | Later milestone |

## Latest verification

- Server tests and strict Clippy passed on commit `faeade7559eb33d8a9952c73f92713e94433b81499ddc9e0e893fc9818994c27`.
- The Leptos WASM build was still running at the time this ledger was updated; verify the latest GitHub Actions run before treating the complete CI pipeline as green.
- Provider registry/country-capability tests have been added after that commit and are awaiting CI.

## Porting rules
1. Match source behavior before redesigning.
2. Mark a feature complete only when its acceptance tests pass.
3. One upstream provider failure must not fail the whole feed.
4. Never return or log API keys.
5. Never forward user cookies to provider websites.
6. Respect platform embed policies; do not proxy arbitrary pages to bypass CSP or frame restrictions.
7. Keep Adult Mode isolated from normal feeds, search and library.
8. Enforce profile restrictions in service code, not only UI.
9. Keep provider and storage contracts replaceable.
10. Compare release builds under identical data, network and provider credentials.

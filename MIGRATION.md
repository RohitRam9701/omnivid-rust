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
| Concurrent provider fan-out and per-source error isolation | Implemented with provider-level status, timeout and error isolation |
| Unified relevance ranking and provider interleaving | Implemented with source-compatible ranking, trending interleave and latest/popular ordering |
| YouTube search, trending, latest, popular, Shorts-filtered and live feeds | Initial implementation |
| Dailymotion search and trending/latest/popular with current geo player embed | Initial implementation; optional profile-specific Player ID supported |
| Reddit public JSON search and video feeds | Initial implementation |
| PeerTube multi-instance search and feeds | Initial implementation |
| Internet Archive search and feeds | Initial implementation |
| Vimeo search and trending/latest/popular feeds | Initial implementation |
| Twitch live streams (OAuth client credentials) | Initial implementation |
| Bilibili search and trending | WBI-signed search and trending adapters implemented; live endpoint reliability still needs runtime checks |
| Niconico, Odysee, TikTok, Instagram Reels and X | Initial adapters implemented; external endpoint reliability and parity tests pending |
| Provider test-connection and settings | Profile-scoped encrypted credential UI and Vimeo token test implemented; test coverage for other credentialed providers pending |
| Country-aware provider availability, language/subreddit/archive mapping | Initial source-compatible restrictions and mappings imported; only selected countries have explicit language/subreddit/archive overrides |
| Unified player and provider-specific fallbacks | Basic embed/external player implemented; hidden-browser proxy intentionally not ported because arbitrary URL proxying introduces SSRF and security risks |
| Original 26-category taxonomy and topic/sub-related-term model | Imported and exposed in Leptos UI |
| Custom profile category CRUD | API and Leptos create/edit/delete UI implemented; nested subcategory/topic editor pending |
| Account registration, login, sessions, profile creation, owner protection, profile switching/deletion and PIN controls | API and Leptos UI implemented; security/integration testing remains |
| Per-profile encrypted provider credentials and provider enable/disable controls | API and Leptos settings UI implemented; saved values are never returned to the client |
| Per-profile saved/watch-later/history/liked library and playlist CRUD/membership | API and Leptos UI implemented; clip API accepts validated source metadata and time ranges, UI pending |

| Custom section CRUD API and Leptos editor | Implemented |
| Channel CRUD and active-channel switching | API and Leptos UI implemented |
| Custom platform CRUD | API and Leptos editor implemented; automatic search adapters for user-added platforms are not included |
| Upload pipeline, captions and comments | Pending |\n| Clip metadata and time-range validation in profile library API | Implemented; Leptos clip creation/browsing UI pending |
| Local / Telegram / WebDAV storage adapters | Pending |
| AI customization and discovery agent | Pending |
| Isolated Adult Mode setup, PIN lockout, session-scoped 30-minute unlock, disable/data deletion and adult library access checks | API and Leptos settings/browse UI implemented; independent age verification pending |\n| Missing runtime support tables for profile unlocks, PIN attempts, active channels, custom platforms and Adult Mode unlocks | Added in migration 0002; runtime migration still needs database-backed smoke testing |
| Leptos 0.8 + WASM discovery UI | `/rust-ui/` includes feed/search, global and country directories, account/profiles, provider settings, history/liked/watch-later, custom categories/sections/channels, Adult Mode management and browsing; playlists, clips, upload and AI parity remain |
| Tauri desktop app | Later milestone |

## Latest verification

- Code commit `f5657ebf1815eae17555230d62955c060a19cd935aea28c25b1b2c30386e6833` passed the complete GitHub Actions pipeline: formatting, server tests, strict Clippy and Leptos WASM build.
- Subsequent commits add benchmark documentation and a reusable k6 script. Their workflow runs are being checked separately.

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

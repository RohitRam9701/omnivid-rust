# Migration and feature parity ledger

Reference commit: a3e237faf6b7c579010c214b0cbc021b21fe3133

| Capability | Rust target | Status |
|---|---|---|
| 195-country catalogue | Rust data model | Ported; 195 entries imported |
| Country-to-platform mapping | Rust data model | Ported; 195 country mappings imported |
| Country directory UI | Axum + HTML/CSS + small browser JS | First milestone implemented |
| Provider abstraction | Rust traits | Pending |
| Concurrent provider fan-out | Tokio | Pending |
| YouTube / Dailymotion / Vimeo | Official API adapters | Pending verification and credentials |
| PeerTube / Reddit / other providers | Provider adapters | Pending policy and rate-limit review |
| Search ranking | Rust search module | Initial tokenizer and relevance scoring foundation |
| Unified player and embeds | Browser media + Rust-controlled UI | Pending; provider rules apply |
| Categories and custom taxonomy | Rust domain model | Pending |
| Family accounts and profiles | PostgreSQL + authorization | Pending |
| Profile PIN and restrictions | Server-enforced policy | Pending |
| Library, playlists, notes, history | PostgreSQL | Pending |
| Uploads and object storage | Streaming pipeline | Pending |
| Workspaces and personalization | Rust domain + UI | Pending |
| Privacy and telemetry controls | Network/privacy audit | Pending |
| Desktop edition | Tauri | Later milestone |

## Porting rules

1. Preserve observable behavior before redesigning it.
2. Claim parity only after equivalent acceptance tests pass.
3. Keep credentials server-side and redact them from logs.
4. Enforce authorization in backend services, not only the UI.
5. Respect provider attribution, embeds, rate limits and terms.
6. Keep HTML, CSS and browser standards; use Rust/WASM where it produces measurable value.

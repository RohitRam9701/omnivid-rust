# OmniVid side-by-side benchmark plan

This document defines a repeatable comparison between:

- **Original:** RohitRam9701/v0-video-platform-aggregation (Next.js, React, TypeScript).
- **Rust rewrite:** RohitRam9701/omnivid-rust (Axum, Tokio, Rust domain/provider code, Leptos/WASM UI).

No performance winner is claimed yet. The measurements below must be collected from release builds under controlled conditions.

## 1. Comparison rules

1. Use the same physical machine, OS build, power mode, browser version and display settings.
2. Build both applications in production/release mode. Do not compare a Rust release binary against a Next.js development server.
3. Use the same PostgreSQL version, schema contents, account/profile setup, platform catalogue and saved-library data where the feature exists in both versions.
4. Use identical provider credentials, provider selection, country, filter, search query and result limits.
5. Run each workload at least five times after one warm-up. Report median and P95; report P99 when the sample count is large enough.
6. Separate application overhead from external provider/network time. Live provider endpoints can change or rate-limit and are not a reliable language benchmark.
7. Do not change caching, concurrency, compression or browser cache settings between implementations without recording the change.
8. Record the commit SHA, build flags, test data size and exact command for every result.

## 2. Workloads

| Workload | What to compare | Primary measurements |
|---|---|---|
| Cold start | Start server and open UI in a clean browser profile | Time to ready, first contentful paint, total startup time |
| Warm start | Restart UI/server with normal caches | Time to ready, time to interactive |
| Idle | Leave the application open without interaction | RSS, CPU, browser memory, background network requests |
| Feed aggregation | Same filter, country, providers and result limit | P50/P95 response time, CPU time, peak RSS |
| Cross-provider search | Same query and providers | P50/P95 response time, results per second, ranking parity |
| Provider parsing | Replay identical recorded provider responses | Items parsed per second, allocations, CPU time |
| Library operations | List, save, like and remove the same records | P50/P95 latency, DB query count |
| Directory rendering | Render global and country-specific platform lists | UI render time, JS/WASM transfer size, browser memory |
| Concurrent load | Fixed arrival rate and concurrency | Throughput, P95/P99 latency, error rate, CPU/RSS |
| Build | Clean production build | Wall time, output size, peak build memory |

## 3. Controlled provider tests

For language/runtime comparisons, store sanitized response fixtures from the same provider responses and replay them through each parser. Keep API keys, cookies, account identifiers and personal data out of fixtures.

For live integration tests, record:
- provider ID and endpoint category;
- country/filter/query;
- request start and completion timestamps;
- HTTP status and retry/timeout behavior;
- number of returned items;
- source status (ok, empty, unsupported, no-key, or error).

Do not interpret a slow external provider as evidence that either language is slower. Report provider/network latency separately from local parsing, merge and ranking time.

## 4. Tools

Use the same tool versions for both implementations where possible. For cold-start timing, use a small external harness that starts the process, polls the health endpoint until it returns HTTP 200, and records time from process spawn to readiness. Use hyperfine for repeatable commands and endpoint timings:

- **HTTP load:** k6 or oha.
- **Command timing:** hyperfine.
- **Rust microbenchmarks:** Criterion.
- **System resources:** OS process metrics; on Linux, /usr/bin/time -v, pidstat and perf where available.
- **Browser performance:** Chromium DevTools Performance and Memory panels.
- **Functional parity:** identical acceptance tests and fixture-based tests.

Example commands (adapt ports and paths to the actual local setup):

~~~bash
# Rust server release build
cargo build --release

# Rust Leptos/WASM release build
cd ui
trunk build --release
cd ..

# HTTP load against the same endpoint and test data
oha -n 1000 -c 20 'http://127.0.0.1:3000/api/feed?filter=trending&country=WORLD'

# Benchmark an already-started API endpoint
hyperfine --warmup 2 'curl -fsS http://127.0.0.1:3000/api/health >/dev/null'

# Repeat against either app by changing BASE_URL
k6 run -e BASE_URL=http://127.0.0.1:3000 -e VUS=10 -e DURATION=30s benchmarks/k6.js

# Optional: test a profile-scoped configuration (keep the session cookie private)
k6 run -e BASE_URL=http://127.0.0.1:3000 -e PROFILE_ID=<profile-uuid> -e COOKIE=<session-cookie> benchmarks/k6.js
~~~

The optional PROFILE_ID and COOKIE variables let the script use encrypted per-profile provider credentials. Never put a real session cookie in the repository or benchmark results. For the original application, use its production build and production start command. Do not use npm run dev as the comparison target.

## 5. Functional and security gates

Performance results are meaningful only after comparable behavior is established. Track each feature as:
- **Parity:** same observable behavior and data contract.
- **Partial:** implemented, but missing source behavior or UI flows.
- **Not ported:** not yet implemented.
- **Intentionally changed:** a documented design or security improvement.

Security checks should include authentication/authorization, profile isolation, credential storage, request timeouts, input validation, dependency auditing, and protection against SSRF and path traversal. The Rust version intentionally does not reproduce arbitrary hidden-browser URL proxying because that can expose server-side network resources.

## 6. Results template

Do not fill this table with estimates. Add a dated row only after collecting measurements.

| Date | Commit | Workload | Original median / P95 | Rust median / P95 | Notes |
|---|---|---|---|---|---|
| Not measured | — | — | — | — | Baseline pending |

## 7. Decision rule

A change is an improvement only when it preserves required functionality and security while improving measured latency, throughput, resource use, reliability or maintainability. A smaller binary or faster microbenchmark alone is not sufficient evidence that the complete application is better.

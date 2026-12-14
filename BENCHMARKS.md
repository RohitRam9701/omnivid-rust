# Side-by-side benchmark protocol

- Same machine, OS, browser version, viewport, network, provider credentials, query, country, data and result count.
- Compare production builds only, not dev server against production.
- Separate cold-cache and warm-cache runs.
- At least 10 repetitions; report median, p95 and p99.
- Record commit SHA, dependency versions, date and test method.

| Area | Metrics |
|---|---|
| Startup | Server ready, FCP, LCP |
| UI | INP, CLS, interaction time, JS/WASM bytes |
| API | p50/p95/p99 latency, throughput, errors |
| Resources | CPU, peak/steady RAM, network bytes |
| Search | End-to-end latency, provider fan-out, ranking quality |
| Reliability | Success rate, timeouts, provider failure recovery |
| Security | Dependency audit, static analysis, authorization tests, secret leaks |
| Privacy | Outbound requests, cookies, storage, telemetry, third parties |
| Design | Screenshot parity, responsive behavior, accessibility |

Do not present mock-provider performance as real-provider performance. Separate application overhead from external provider latency. Missing features are not a speed improvement.

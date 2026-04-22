# RTVLAS Reviewer Package

This repository is a clean reviewer package for `DAF26BZ01-NV008 Runtime Assured Autonomy`.

RTVLAS is a low-compute runtime assurance prototype for autonomy-adjacent sensor,
timing, and command-feasibility monitoring. This GitHub repository is arranged
so a government reviewer can understand the concept, inspect the implementation,
and verify the current evidence quickly from the repo homepage.

It is organized around one evaluation path:

- `docs/`: proposal-facing material aligned to the DAF topic
- `native/`: the Rust core, C ABI, C++ validator, and replay tooling
- `evidence/`: committed scorecards, proof logs, traces, and benchmark outputs
- `reference/`: the topic PDF used to build the package narrative

## Reviewer Quick Links

- [Package overview](docs/README.md)
- [Topic alignment](docs/TOPIC_ALIGNMENT.md)
- [Technical volume draft](docs/VOLUME_2_DRAFT.md)
- [Evidence traceability](docs/EVIDENCE_TRACEABILITY.md)
- [Current scorecard](evidence/scorecard.json)
- [Current benchmark summary](evidence/benchmark_summary.json)
- [Native technical specification](native/docs/TECHNICAL_SPEC.md)

## Primary Entry Point

From the repository root:

```bash
./scripts/prepare_nv008_package.sh
```

That command rebuilds the native evaluator, reruns the benchmark suite, and refreshes the committed artifacts under `evidence/`.

## Open First

1. [docs/README.md](docs/README.md)
2. [docs/TOPIC_ALIGNMENT.md](docs/TOPIC_ALIGNMENT.md)
3. [docs/VOLUME_2_DRAFT.md](docs/VOLUME_2_DRAFT.md)
4. [evidence/scorecard.json](evidence/scorecard.json)
5. [native/docs/TECHNICAL_SPEC.md](native/docs/TECHNICAL_SPEC.md)

## Current Evidence Snapshot

These are the current committed research results in this package:

| Scenario | Detection latency | Avg runtime | HMAC status | Survival metric |
| --- | ---: | ---: | --- | --- |
| `spoofed` | `3 frames` | `0.045 ms/frame` | `VALID` | `11.4s` |
| `jammed_then_spoofed` | `33 frames` | `0.039 ms/frame` | `VALID` | `11.4s` |
| `time_shift` | `55 frames` | `0.039 ms/frame` | `VALID` | `4.5s` |
| `infeasible_command` | `1 frame` | `0.037 ms/frame` | `VALID` | `N/A` |
| `corridor_breach` | `6 frames` | `0.040 ms/frame` | `VALID` | `N/A` |

Current build metadata from [evidence/scorecard.json](evidence/scorecard.json):

- build timestamp: `2026-04-22T17:49:06Z`
- git hash: `dccce36e4eda`
- performance profile: `FAST_FIXED_WINDOW`
- scenario success: `100.0%`

## Current Package Position

This is a research prototype and reviewer bundle, not a flight-certified product.

What it does show:

- a real native runtime-assurance implementation in Rust and C++
- fixed-struct, low-compute per-frame analysis
- signed binary proof logging with `HMAC-SHA256`
- reproducible scenario scorecards for spoofing, timing, and command-feasibility faults
- a clear path from prototype evidence to Phase I work scope

What it does not claim:

- flight release authority
- completed hardware-in-the-loop validation
- certification or operational deployment

## Repository Intent

This repo is optimized for reviewability on GitHub:

- root README explains the package and links to the right artifacts
- `docs/` carries the proposal and transition narrative
- `native/` contains the implementation and exact math
- `evidence/` contains the committed reproducible outputs
- `scripts/prepare_nv008_package.sh` refreshes the package end-to-end

## Quick Build Notes

- Rust toolchain available through `$HOME/.cargo/env`
- CMake 3.22 or newer
- Python 3 for the dataset, evidence, and dashboard tooling

## License

Source files in this package are provided under Apache 2.0. See `LICENSE`.

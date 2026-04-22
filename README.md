# RTVLAS Reviewer Package

[![Topic](https://img.shields.io/badge/Topic-DAF26BZ01--NV008-0A3D62)](docs/TOPIC_ALIGNMENT.md)
[![Focus](https://img.shields.io/badge/Focus-Runtime_Assured_Autonomy-1B4F72)](docs/README.md)
[![Core](https://img.shields.io/badge/Core-Rust_%2B_C%2B%2B-1F618D)](native/README.md)
[![Evidence](https://img.shields.io/badge/Proof-HMAC--SHA256-117A65)](evidence/README.md)
[![Latency](https://img.shields.io/badge/Attack_Path-%3C0.05_ms%2Fframe-B9770E)](evidence/scorecard.json)

This repository is a clean reviewer package for `DAF26BZ01-NV008 Runtime Assured Autonomy`.

RTVLAS is a low-compute runtime assurance prototype for autonomy-adjacent sensor,
timing, and command-feasibility monitoring. This GitHub repository is arranged
so a government reviewer can understand the concept, inspect the implementation,
and verify the current evidence quickly from the repo homepage.

## In One Sentence

RTVLAS watches the telemetry story an autonomous platform is telling, detects
when that story becomes physically or temporally incoherent, and emits signed
evidence explaining exactly when and why trust should be reduced.

It is organized around one evaluation path:

- `docs/`: proposal-facing material aligned to the DAF topic
- `native/`: the Rust core, C ABI, C++ validator, and replay tooling
- `evidence/`: committed scorecards, proof logs, traces, and benchmark outputs
- `reference/`: the topic PDF used to build the package narrative

## Reviewer Quick Links

- [Executive summary](docs/EXECUTIVE_SUMMARY.md)
- [Package overview](docs/README.md)
- [Topic alignment](docs/TOPIC_ALIGNMENT.md)
- [Technical volume draft](docs/VOLUME_2_DRAFT.md)
- [Evidence traceability](docs/EVIDENCE_TRACEABILITY.md)
- [Current scorecard](evidence/scorecard.json)
- [Current benchmark summary](evidence/benchmark_summary.json)
- [Native technical specification](native/docs/TECHNICAL_SPEC.md)

## System View

```mermaid
flowchart LR
    A["Autonomy Telemetry<br/>GPS / IMU / Timing / Command Stream"] --> B["RTVLAS Runtime Monitor"]
    B --> C["5-Frame Windowed Consensus"]
    B --> D["Fixed-Point Temporal Skew Monitor"]
    B --> E["Command Envelope / Corridor Checks"]
    C --> F["Trust Score + Health Mask"]
    D --> F
    E --> F
    F --> G["RTVPROOF Signed Event Log"]
    F --> H["Frame-Level Trace Export"]
    F --> I["Recovery Estimate (Research)"]
```

## Why This Repo Matters

| Current practice | RTVLAS angle |
| --- | --- |
| Sensor-specific thresholding catches obvious faults but misses low-and-slow attacks | Rolling consensus and temporal checks accumulate weak evidence over time |
| Navigation resilience products often focus on continuation, not proof of compromise | RTVLAS focuses on runtime fault declaration and signed forensic evidence |
| Proposal repos are often slides only | This repo includes runnable native code, reproducible scorecards, proof logs, and trace outputs |

## Review Paths

### 5-minute reviewer path

1. Read [docs/EXECUTIVE_SUMMARY.md](docs/EXECUTIVE_SUMMARY.md).
2. Read [docs/QUAD_CHART.md](docs/QUAD_CHART.md).
3. Open [evidence/scorecard.json](evidence/scorecard.json).

### 20-minute technical path

1. Read [docs/TOPIC_ALIGNMENT.md](docs/TOPIC_ALIGNMENT.md).
2. Read [docs/VOLUME_2_DRAFT.md](docs/VOLUME_2_DRAFT.md).
3. Read [native/docs/TECHNICAL_SPEC.md](native/docs/TECHNICAL_SPEC.md).
4. Inspect [evidence/spoofed_trace.json](evidence/spoofed_trace.json).

### Rebuild path

1. Run [`./scripts/prepare_nv008_package.sh`](scripts/prepare_nv008_package.sh).
2. Review refreshed artifacts under [evidence/](evidence/).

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

## What A Reviewer Can Verify Directly

- the repo contains a real native implementation in [native/](native/)
- the FFI surface is explicit in [native/include/rtvlas_native.h](native/include/rtvlas_native.h)
- the core logic is inspectable in [native/src/engine.rs](native/src/engine.rs)
- the evaluation workflow is reproducible through [native/scripts/evaluate_all.sh](native/scripts/evaluate_all.sh)
- the evidence outputs are committed and reviewable in [evidence/](evidence/)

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
- root README surfaces the architecture and current metrics immediately
- `docs/` carries the proposal and transition narrative
- `native/` contains the implementation and exact math
- `evidence/` contains the committed reproducible outputs
- `scripts/prepare_nv008_package.sh` refreshes the package end-to-end

## Repo Map

| Path | Purpose |
| --- | --- |
| [docs/](docs/) | proposal narrative, alignment, reviewer guidance, and transition planning |
| [native/](native/) | Rust core, C ABI, C++ harness, evaluator, benchmark, and visualization tooling |
| [evidence/](evidence/) | committed scorecards, traces, proof logs, and benchmark summaries |
| [reference/](reference/) | source topic PDF for reviewer cross-checking |
| [scripts/](scripts/) | one-command package refresh |

## Quick Build Notes

- Rust toolchain available through `$HOME/.cargo/env`
- CMake 3.22 or newer
- Python 3 for the dataset, evidence, and dashboard tooling

## License

Source files in this package are provided under Apache 2.0. See `LICENSE`.

# RTVLAS Evidence Traceability For NV008

This document maps proposal claims to concrete repo artifacts so the submission can stay disciplined and reviewable.

## Claim To Artifact Matrix

| Claim | Primary artifact | Supporting artifact | Notes |
| --- | --- | --- | --- |
| RTVLAS has a real native implementation | [../native/Cargo.toml](../native/Cargo.toml) | [../native/src/lib.rs](../native/src/lib.rs) | Memory-safe Rust core with C ABI |
| The hot path is low-compute and fixed-struct | [../native/src/engine.rs](../native/src/engine.rs) | [../native/README.md](../native/README.md) | Fixed-size structs, no heap allocation in core hot path |
| RTVLAS can run as an offline or live ingest agent | [../native/src/bin/rtvlas_agent.rs](../native/src/bin/rtvlas_agent.rs) | [../native/tools/mavlink_udp_replay.py](../native/tools/mavlink_udp_replay.py) | Supports CSV, MAVLink CSV, `.tlog`, UDP, and serial shadow modes |
| RTVLAS provides a stable FFI boundary | [../native/include/rtvlas_native.h](../native/include/rtvlas_native.h) | [../native/include/rtvlas_cpp.hpp](../native/include/rtvlas_cpp.hpp) | Suitable for avionics-adjacent integration work |
| RTVLAS performs runtime fault determination | [../native/src/engine.rs](../native/src/engine.rs) | [VOLUME_2_DRAFT.md](./VOLUME_2_DRAFT.md) | Rolling residual, temporal status, trust score, health mask, and command-feasibility checks |
| RTVLAS exports forensic evidence | [../native/src/logging.rs](../native/src/logging.rs) | [../native/docs/TECHNICAL_SPEC.md](../native/docs/TECHNICAL_SPEC.md) | Binary proof log plus full-frame trace |
| RTVLAS has an evaluator workflow | [../native/scripts/evaluate_all.sh](../native/scripts/evaluate_all.sh) | [../native/scripts/benchmark_agent.sh](../native/scripts/benchmark_agent.sh) | Produces scorecards, proof logs, traces, and benchmark summaries |
| RTVLAS has a reviewer-facing evaluation path | [REVIEWER_GUIDE.md](./REVIEWER_GUIDE.md) | [../evidence/scorecard.json](../evidence/scorecard.json) | Reviewer flow is centered on docs, evidence, and native replay tooling |
| RTVLAS has a credible Phase I to II path | [PHASE_I_SOW.md](./PHASE_I_SOW.md) | [SHADOW_MODE_FLIGHT_TEST_PLAN.md](./SHADOW_MODE_FLIGHT_TEST_PLAN.md) | Shows HIL, shadow mode, and transition path |

## Current Measured Evidence To Reuse

Current repo-referenced metrics that already appear in the government package docs:

- evaluator scenario success `100.0%`
- attack-path latency under `0.06 ms/frame`
- agent host benchmark under `0.03 ms/frame` on the best non-nominal command/spoof cases in recent packaged runs
- simulated jam-then-spoof survival time of `11.4 s`
- infeasible-command detection in `1 frame`
- corridor-breach detection in `6 frames`
- HMAC-SHA256 proof integrity path

These are research metrics and should remain labeled as such.

## Safe Claims

- low-compute runtime verification prototype
- signed event logging and trace export
- offline and live shadow-mode ingestion path
- research-stage mitigation and recovery-state estimation
- government-evaluable Phase I feasibility platform

## Unsafe Claims

- production-ready RTAA system
- certified avionics subsystem
- deployed military platform integration
- proven fleet autonomy assurance
- complete mitigation authority over a flight controller

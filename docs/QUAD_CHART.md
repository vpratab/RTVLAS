# RTVLAS Quad Chart

`DAF26BZ01-NV008 Runtime Assured Autonomy`

| Problem | Solution |
| --- | --- |
| Air Force autonomy stacks will produce increasingly complex and nondeterministic outputs that cannot be fully certified upfront. A platform can fail not only from spoofed sensors, but from autonomy-generated paths or behaviors that are infeasible, stale, or outside mission constraints. | RTVLAS is a lightweight `Runtime Assured Autonomy` supervisor layer. It monitors autonomy-adjacent telemetry and command streams in real time, detects sensor/timing/command incoherence, and emits signed evidence plus mitigation-ready supervisory outputs. |

| Technical Approach | Proof / Current Status |
| --- | --- |
| Rust native core with fixed-size frame structs, rolling 5-frame consensus, temporal skew monitor, command-feasibility residuals, trust/health outputs, HMAC-SHA256 proof logs, and replay/shadow-mode ingest through a stable C ABI. | Current packaged scorecard: `100.0%` scenario success across `nominal`, `spoofed`, `intermittent`, `jammed_then_spoofed`, `stealth_drift`, `time_shift`, `infeasible_command`, and `corridor_breach`. Detection latency: `infeasible_command = 1 frame`, `corridor_breach = 6 frames`, `spoofed = 3 frames`. Jammed-then-spoofed analytical survival: `11.4 s`. All proof logs: `VALID`. |

## Differentiation

- not another autonomy planner
- not just a GPS spoofing threshold
- not a black-box classifier with no evidence trail
- compact enough for real-time embedded evaluation
- explicit support for autonomy-command feasibility, timing integrity, and signed forensics

## Phase I Deliverable

Deliver a feasibility-stage RTAA architecture and evaluator package that:

- monitors autonomy outputs and downstream state in real time
- identifies infeasible, incorrect, or corridor-violating behavior
- provides trust, health, temporal, and reject-state outputs
- packages all decisions with signed forensic evidence

## Phase II Transition

- software-in-the-loop and hardware-in-the-loop maturation
- PX4 / ArduPilot-class surrogate integration
- real-time lab evaluation against Air Force-relevant autonomy use cases
- shadow-mode airborne demonstration on a surrogate unmanned platform

## Reviewer Sound Bite

`RTVLAS is the runtime referee for autonomy. It does not replace the aircraft brain; it tells you when the brain is no longer behaving safely or credibly, and it proves why.`

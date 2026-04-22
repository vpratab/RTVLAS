# RTVLAS Volume 2 Draft

`Draft technical volume for DAF26BZ01-NV008 Runtime Assured Autonomy`

## 1. Identification Of The Problem And Opportunity

Air Force autonomy programs are moving toward increasingly complex and nondeterministic flight-level and mission-level autonomy. The `DAF26BZ01-NV008 Runtime Assured Autonomy` topic exists because those autonomy functions will not be fully certifiable upfront across the full operational envelope, yet they will still be expected to operate in time-sensitive and contested missions. The Air Force therefore needs a runtime assurance layer that can determine when autonomy outputs have become infeasible, incorrect, or non-optimal, and then trigger safer reversionary behavior before the platform or mission is lost.

RTVLAS addresses that problem with a lightweight runtime verification layer designed to sit between autonomy-adjacent telemetry streams and higher-level supervisory logic. The current prototype is not pitched as a replacement for the autonomy stack. It is pitched as the `Runtime Assured Autonomy` supervisor that watches for autonomy outputs and downstream sensor consequences that stop making sense, and that then emits signed evidence and mitigation-ready supervisory outputs.

The operational gap can be summarized simply:

- a platform can be navigationally deceived or mission-diverted before a conventional alarm fires
- a mission autonomy function can produce a path or behavior that is kinematically infeasible, temporally inconsistent, or outside the intended corridor
- many systems can continue operating on incorrect state because no dedicated runtime verification layer exists to say when trust must be withdrawn

RTVLAS is designed to fill that gap with a compact, auditable, real-time supervisor.

## 2. Technical Innovation

The technical novelty of RTVLAS is the combination of four properties that are usually not present together in a small Phase I prototype:

1. `Windowed runtime verification`
RTVLAS does not make a one-frame decision from a single threshold. It uses a fixed-size rolling window to evaluate whether disagreement is persistent, coherent, and increasing. That reduces false positives from single-sample glitches while preserving sensitivity to stealthier low-and-slow faults.

2. `Temporal integrity as a first-class signal`
The engine treats time integrity as a monitored quantity, not an implicit assumption. It compares incoming timestamps to a local monotonic reference and can declare a temporal breach when the skew exceeds a derived threshold. This catches replay-like and timing-shift faults that can otherwise look spatially plausible.

3. `Autonomy-command feasibility checks`
The upgraded prototype extends beyond navigation-integrity checks and now evaluates whether autonomy-style command outputs remain feasible and mission-safe. The engine can score:

- commanded velocity versus actual platform response
- commanded heading versus achievable heading behavior
- commanded climb rate versus platform climb limits
- corridor departure relative to a mission corridor

This is the critical bridge from a “spoofing detector” to a real `Runtime Assured Autonomy` argument.

4. `Forensic chain of custody`
Every reject-class event is captured in a binary `RTVPROOF` log with an HMAC-SHA256 signature, and optional frame-by-frame traces record the engine’s internal math. This gives the government an evidence trail for what happened, when it happened, and why the system reacted.

## 3. Current Prototype Architecture

RTVLAS is organized around a low-compute Rust native core with a stable C ABI and C++ validation harness.

Current components:

- `rtvlas-core`
  - fixed-size frame structs
  - rolling residual consensus logic
  - temporal skew monitor
  - command-feasibility checks
  - trust score and health mask outputs
- `rtvlas-agent`
  - offline replay from CSV, MAVLink CSV, `.tlog`, and binary logs
  - UDP and serial ingest for shadow-mode evaluation
  - proof-log and trace export
- `rtvlas_validator`
  - C++ harness for evaluator-friendly flight-log replay
- `dashboard` and reviewer package
  - playback and evidence inspection path for a government reviewer

The current frame contract includes platform state, GPS state, inertial state, timing, and a compact command-state representation:

- commanded velocity
- commanded heading
- commanded climb rate
- corridor error and corridor half-width
- command validity mask

This is intentionally low-dimensional. The Phase I objective is to prove feasibility and integration discipline, not to bury the runtime assurance path under a large model.

## 4. Technical Approach

### 4.1 Windowed Consensus

For each frame, RTVLAS computes a set of residuals that summarize disagreement between expected and observed behavior. Existing residual classes include:

- inertial versus GPS velocity and position disagreement
- barometric versus lidar altitude disagreement
- airspeed versus body-motion disagreement
- optical-flow inconsistency
- thermal-power mismatch
- degraded GPS quality

The upgraded prototype adds autonomy-feasibility residuals:

- command tracking residual
- command envelope residual
- corridor breach residual

These residuals are rolled through a fixed window. The engine computes:

- rolling mean residual
- rolling residual variance
- rolling replay score
- dynamic threshold scaled by motion smoothness

This allows RTVLAS to ignore one-frame glitches while still rejecting sustained command or sensor faults.

### 4.2 Temporal Skew Monitor

Each incoming timestamp is compared against a locally maintained monotonic reference. The expected inter-frame interval is updated using a fixed-point style smoothing step rather than a heavy floating-point time model. If skew exceeds the adaptive threshold, the engine raises a `TEMPORAL_BREACH`.

This is relevant to `NV008` because incorrect autonomy does not only come from a bad path. It can also come from delayed, replayed, or semantically stale state delivered to the autonomy stack.

### 4.3 Command Feasibility Layer

The new command-feasibility layer is the strongest `NV008` alignment improvement in the current repo.

It evaluates three command classes:

`Command tracking`
- Is the aircraft actually moving in a way that is consistent with the commanded velocity, heading, and climb rate?

`Command envelope`
- Is the command itself feasible relative to platform limits such as maximum speed, maximum climb rate, and allowable heading-rate change?

`Mission corridor`
- Is the platform remaining inside the intended corridor for the commanded path?

These checks allow RTVLAS to catch autonomy outputs that are wrong even when the sensors themselves are not obviously spoofed.

### 4.4 Mitigation Supervisor Interface

The current prototype remains advisory and research-grade. It does not claim flight-control authority. It does, however, expose the supervisory outputs needed for later Phase II maturation:

- trust score
- health mask
- temporal status
- reject / blackout decision
- recovery estimate for simulated safe-state analysis

This is the correct Phase I posture for a runtime assurance system intended to reduce certification burden rather than bypass it.

## 5. Measured Prototype Results

All results below come from the current native evaluation path in [evaluate_all.sh](../native/scripts/evaluate_all.sh) and the packaged scorecard in [scorecard.json](../evidence/scorecard.json).

Current packaged scorecard:

- scenario success: `100.0%`
- exact build timestamp, git hash, and performance profile are recorded in the packaged [scorecard.json](../evidence/scorecard.json)

### Evaluated scenarios

- nominal
- spoofed
- intermittent spoof
- jammed-then-spoofed
- stealth drift
- time shift
- infeasible command
- corridor breach

### Key measured outcomes

`Nominal behavior`
- zero flagged nominal frames

`Navigation and timing fault cases`
- spoofed detection latency: `3 frames`
- intermittent detection latency: `3 frames`
- jammed-then-spoofed detection latency: `33 frames`
- stealth drift detection latency: `44 frames`
- time-shift detection latency: `55 frames`
- jammed-then-spoofed simulated survival time: `11.4 s`

`Autonomy fault cases`
- infeasible-command detection latency: `1 frame`
- corridor-breach detection latency: `6 frames`

`Runtime cost`
- recent packaged evaluator attack-case latency remained under `0.06 ms/frame`
- recent packaged evaluator estimated overhead remained under `~100k cycles/frame` using the documented 1.8 GHz reference assumption

Host-side release benchmark from [benchmark_summary.json](../evidence/benchmark_summary.json):

- recent non-nominal host benchmark runs remained under `0.03 ms/frame` on `spoofed` and `infeasible_command`
- recent `time_shift` host benchmark runs remained around `0.03 ms/frame`
- the exact packaged benchmark numbers are recorded in [benchmark_summary.json](../evidence/benchmark_summary.json)

These are host benchmark numbers, not target-flight-computer certification claims.

`Forensic integrity`
- all packaged proof logs validated as `HMAC-SHA256` signed with `VALID` status

## 6. Phase I Objectives

The Phase I objective is to mature RTVLAS from a strong runtime-verification prototype into an `RTAA` feasibility package aligned to the Air Force topic language.

Specific objectives:

1. define a complete RTAA architecture around the RTVLAS core
2. show black-box fault determination against autonomy-adjacent telemetry and command streams
3. refine mitigation-state transitions and reversion hooks
4. demonstrate replay, timing, and command-feasibility scenarios in desktop and software-in-the-loop evaluation
5. produce a Phase II path to real-time integration and surrogate airborne shadow mode

## 7. Phase I Work Plan

### Task 1: RTAA Architecture Definition

- freeze the core input/output contract
- define the fault-determination and mitigation-supervisor partition
- document required sensor and information pathways

### Task 2: Fault Determination Maturation

- harden the residual library
- tune dynamic thresholds against nominal and degraded runs
- expand autonomy-fault scenario coverage

### Task 3: Mitigation Supervisor Prototype

- define advisory state transitions
- specify reversion hooks for loiter, restart, and return logic
- document authority boundaries for Phase I

### Task 4: Integration Readiness

- align message contracts with PX4 / ArduPilot-adjacent telemetry
- preserve the C ABI for companion-compute integration
- validate replay parity across ingest modes

### Task 5: Government Review Package

- maintain reproducible scorecards
- maintain signed proof logs
- deliver a reviewer bundle with traceability from claim to artifact

## 8. Expected Deliverables

- RTAA architecture package
- evaluator-ready native build and replay harness
- signed proof-log and trace package
- refined Phase I SOW and Phase II roadmap
- surrogate integration plan for real-time lab evaluation

## 9. Transition And Dual-Use Potential

The direct Air Force transition path is into autonomy programs that need runtime oversight rather than another autonomy planner. RTVLAS is particularly well matched to programs where:

- autonomy is already present or being introduced
- certifiability of the autonomy internals is difficult
- operational risk from wrong autonomy outputs is high
- an auditable supervisory layer can accelerate adoption

The same core runtime assurance pattern also extends to:

- surrogate sUAS flight-test platforms
- collaborative unmanned systems
- advanced air mobility autonomy
- high-consequence civilian autonomy where wrong state or wrong command is mission-critical

## 10. Why RTVLAS Is A Credible Phase I Candidate

RTVLAS is credible for `NV008` because it already has the three things that many Phase I proposals only promise:

1. `real code`
There is a working Rust core, a working C ABI, and a working C++ harness.

2. `real evidence`
There is a reproducible evaluator with scorecards, proof logs, traces, and a package builder.

3. `real alignment`
The system now checks both telemetry integrity and autonomy-command feasibility, which is directly responsive to the Air Force requirement for runtime assured autonomy.

The repo is not claiming production readiness. It is claiming Phase I feasibility with unusually strong implementation discipline and an unusually clear path to Phase II maturation.

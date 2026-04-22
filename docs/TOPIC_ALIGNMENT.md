# RTVLAS Alignment To DAF26BZ01-NV008

Official source: [DAF_26.BZ_R1_PH I.pdf](../reference/DAF_26.BZ_R1_PH%20I.pdf), pages `14-18`.

## Simple Readout

`NV008` is asking for a runtime assurance layer that watches autonomy in operation, determines when the autonomy is producing infeasible, incorrect, or non-optimal outputs, and triggers safer fallback behavior. RTVLAS aligns strongly with the monitoring and fault-determination side of that ask, and partially with the mitigation side.

## Alignment Matrix

| NV008 ask | Official topic meaning | RTVLAS status | Evidence in repo | Gap to close |
| --- | --- | --- | --- | --- |
| Runtime monitoring of autonomy | A black-box or semi-agnostic monitor should watch autonomy effects in operation | Strong | `native/src`, `native/src/bin/rtvlas_agent.rs`, `native/README.md` | Add direct interfaces to an autonomy command stream rather than only navigation-adjacent telemetry |
| Fault detection and isolation | Detect when autonomy outputs are infeasible, incorrect, or non-optimal | Strong for sensor-integrity, timing, and low-dimensional command-feasibility faults | `native/scripts/evaluate_all.sh`, `evidence/`, `docs/VOLUME_2_DRAFT.md` | Extend from low-dimensional command checks into richer mission-level COA scoring |
| Safety and mission-effect monitoring | Faults should be inferred from their effect on safety, performance, or mission progress | Strong | rolling residuals, trust score, health mask, temporal status, recovery traces | Need mission-objective scoring, corridor checks, and autonomy mission rubrics |
| Platform/fleet safety monitoring | Monitor envelopes, airspace, maneuver feasibility, and deconfliction | Partial to strong at single-platform level | current engine now monitors motion consistency, timing integrity, command envelope feasibility, and corridor breach | Add geofence, multi-ship deconfliction, and explicit fleet state checks |
| Mitigation response | Trigger loiter, restart, reversionary autonomy, RTB, or ditch procedures | Partial | recovery estimator and simulated recovery path in trace output | Promote research recovery logic into an explicit mitigation supervisor API and state machine |
| Interface and communication design | Phase I should define interfaces, communication pathways, and required sensor suites | Strong | C ABI, MAVLink replay/live ingest, docs on UAV integration | Formalize A-GRA-aligned interface spec and message contract |
| Sensor suite definition | Identify onboard and external information sources required for RTAA | Partial | current prototype uses GPS, IMU, timing, and derived trust metrics | Expand to baro, optical flow, corridor constraints, and external fleet context |
| Use-case driven feasibility study | Show representative scenarios in desktop simulation | Strong | synthetic scenarios, public spoofing cases, reviewer demo, evaluation harness | Add mission-level autonomy fault scenarios, not only navigation deception |
| Phase II maturation path | Provide a credible plan to mature into real-time lab and platform testing | Strong | `docs/PHASE_I_SOW.md`, `docs/REAL_UAV_INTEGRATION_ARCHITECTURE.md`, `docs/SHADOW_MODE_FLIGHT_TEST_PLAN.md` | Name a target surrogate platform and reference architecture more explicitly |

## Bid Position

RTVLAS should not be pitched as a full autonomy system. It should be pitched as a `Runtime Assured Autonomy supervisor layer` that:

- watches autonomy outputs and their downstream sensor consequences
- detects incoherent or unsafe autonomy behavior in real time
- provides signed forensic evidence for why the fault was declared
- supplies the gating and mitigation hooks needed for reversionary behavior

That framing matches the topic much better than positioning RTVLAS as anti-spoofing alone.

## What To Emphasize In The Proposal

1. `Fault determination`: RTVLAS already has low-compute, real-time consistency checking and temporal integrity logic.
2. `Black-box compatibility`: the monitor does not require invasive integration with the internals of an autonomy model to detect consequential faults.
3. `Mitigation readiness`: the current prototype already contains recovery-state estimation and health/trust telemetry that can be promoted into an RTAA mitigation API.
4. `Evidence and trust`: HMAC-signed proof logs and frame-level traces support evaluation, certification support, and post-mission review.

## What To Not Overclaim

- Do not claim certified flight authority.
- Do not claim fleet-level assurance has already been demonstrated.
- Do not claim full RTAA completion against all autonomy fault classes.
- Do not claim hardware validation on operational government aircraft.

## Recommended Proposal Thesis

The cleanest thesis for `NV008` is:

> RTVLAS is a lightweight runtime assurance layer that detects autonomy-induced safety and mission-integrity faults from telemetry and timing effects, then exposes the trusted evidence and supervisory hooks required to transition an unmanned platform into safer reversionary behavior.

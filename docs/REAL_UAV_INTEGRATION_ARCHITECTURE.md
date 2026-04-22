# RTVLAS Real UAV Integration Architecture

## Purpose

This document defines the recommended architecture for moving RTVLAS from an
offline research prototype into a real UAV prototype environment that is
credible for U.S. government evaluation.

The objective is not immediate flight-critical deployment. The objective is to
get RTVLAS airborne safely, legally, and convincingly on a real UAV in a form
that:

- preserves the low-compute design intent
- minimizes integration risk
- does not require modification of core flight-control logic in the first phase
- generates airborne evidence suitable for SBIR / AFWERX / government review

## 1. Recommended Integration Strategy

### 1.1 Primary Recommendation

RTVLAS should first be deployed as a **companion-computer integrity service**
running in **shadow mode** on a **Blue UAS / NDAA-compliant or sponsor-approved
surrogate UAV platform**.

That means:

- RTVLAS does not initially command the autopilot
- RTVLAS observes telemetry in real time
- RTVLAS computes integrity verdicts and proof logs onboard
- RTVLAS publishes trust and health status to a ground control or supervisory
  interface
- RTVLAS is treated as an advisory / evaluation payload during first flights

### 1.2 What Not To Do First

Do not begin with:

- autopilot firmware modification
- inline control-loop insertion
- autonomous takeover logic
- live operational military aircraft
- tightly coupled flight-critical decision authority

Those steps multiply certification, safety, and sponsor risk before the system
has earned trust in airborne evaluation.

## 2. Target Deployment Topology

### 2.1 Initial Airborne Architecture

The initial prototype architecture should be:

`Sensors -> Flight Controller / Estimator -> MAVLink or local telemetry bridge -> Companion Computer -> RTVLAS Agent -> Proof Log / Trace / GCS Advisory`

The flight controller remains authoritative for:

- state estimation
- control
- navigation
- flight-safety logic

RTVLAS remains responsible for:

- ingesting selected estimator and sensor-state telemetry
- verifying motion and timing integrity
- computing trust and health state
- producing signed evidence
- publishing advisory outputs

### 2.2 Why Companion-Computer First Is Correct

This architecture is preferred because it:

- avoids destabilizing the flight-critical control path
- lets RTVLAS use standard telemetry interfaces already present on many test
  platforms
- allows the system to fail independently without affecting flight control
- supports rapid iteration of thresholds and logging behavior
- creates a clean government story: “observer first, authority later if
  warranted”

## 3. Recommended Air Vehicle Category

### 3.1 First Prototype Platform

The first real-aircraft integration should be on one of the following:

- a sponsor-approved PX4 or ArduPilot-class small UAS
- a Blue UAS / NDAA-compliant surrogate drone
- a contractor-owned or government-lab-owned test aircraft specifically
  approved for companion-payload evaluation

### 3.2 Why Surrogate Platforms First

Surrogate or approved test platforms are the correct starting point because
they let the program answer the most important near-term questions:

- can RTVLAS ingest real telemetry robustly?
- does RTVLAS stay quiet on nominal flights?
- does RTVLAS preserve timing and trust signals under real scheduler jitter and
  real RF conditions?
- does the proof pipeline remain intact in airborne operation?

Those questions can and should be answered before any discussion of operational
platform integration.

## 4. Onboard Compute Architecture

### 4.1 Recommended Compute Split

The airborne software should be split into:

1. `rtvlas-core`
   - Rust
   - fixed-size hot-path logic only
   - no dynamic allocation in per-frame processing
   - no file I/O
   - portable to embedded targets later

2. `rtvlas-agent`
   - Rust on Linux
   - telemetry ingest and normalization
   - binary proof-log writing
   - optional sampled trace export
   - ground-control status publication
   - watchdog / health supervision

3. `rtvlas-bridge`
   - autopilot-specific adapter layer
   - MAVLink, uORB, or vendor transport as appropriate
   - responsible only for mapping live vehicle data into the stable frame ABI

### 4.2 Why This Split Matters

This split preserves:

- a minimal low-compute integrity engine
- a practical airborne prototype path on Linux companion hardware
- a future path to `no_std` / RTOS / MCU deployment if later required

## 5. Data Streams Required in Airborne Operation

### 5.1 Minimum Streams for Current RTVLAS Core

The current engine expects low-dimensional telemetry, not raw full-rate sensor
payloads.

Minimum required live inputs:

- `timestamp_micros`
- `frame_id`
- local position estimate in NED
- local velocity estimate in NED
- GPS-reported position
- GPS-reported velocity
- IMU acceleration
- IMU angular rate
- GPS HDOP or equivalent quality proxy
- GPS satellite count or equivalent tracking-quality proxy

### 5.2 Recommended Additional Inputs

For stronger airborne discrimination, the prototype should also ingest when
available:

- barometric altitude
- rangefinder or lidar altitude
- airspeed for fixed-wing platforms
- optical-flow-derived motion cue for multirotor or low-altitude platforms

### 5.3 Inputs Not Yet Required For Initial Airborne Prototype

The first airborne prototype does not require:

- SDR capture
- raw correlator outputs
- raw GNSS I/Q samples
- onboard neural inference
- high-rate video processing inside RTVLAS

Those may become later enhancements, but they are not required for the first
credible field prototype.

## 6. Timing and Sampling Strategy

### 6.1 Initial Runtime Target

The current prototype is tuned around a `10 Hz` verification cadence.

That should remain the initial live target because:

- it matches the current threshold assumptions
- it reduces integration burden
- it is already sufficient to show sub-second to multi-second attack detection
  behavior depending on attack class

### 6.2 Recommended Sampling Policy

Initial live policy:

- autopilot state estimator: source rate native to FC
- RTVLAS ingest decimated or normalized to `10-20 Hz`
- proof log: event-driven
- full trace: sampled or test-mode only

### 6.3 Why Not Run Faster Immediately

Running the current logic at higher rates without retuning would:

- change temporal-skew assumptions
- change replay-window behavior
- change breach timing
- complicate cross-comparison with the current benchmark evidence

The correct first-airborne move is stable replication of the current logic, not
premature retuning.

## 7. Hardware Recommendation

### 7.1 Minimum Practical Airborne Compute Target

For the current codebase as deployed in a real UAV prototype:

- Linux-capable ARM companion computer
- one A53/A55-class core is sufficient
- `128 MB RAM` minimum
- `256 MB+` preferred
- tens of MB storage reserved for binary, logs, and temporary traces

### 7.2 Why Linux Companion Hardware Is the Right First Step

The current repo still uses:

- `std`
- file logging
- host-style runtime assumptions
- C++ harness integration

Therefore, Linux companion deployment is the most direct real-aircraft path
today.

### 7.3 Future Embedded Target

A future stripped `rtvlas-core` is plausibly portable to:

- Cortex-M7 class
- RTOS-class embedded targets
- or dedicated safety processor environments

But that is a second-stage effort, not the first airborne prototype.

## 8. Logging and Storage Design

### 8.1 Always-On Airborne Logging

Always-on in airborne prototype mode:

- binary proof log
- build metadata
- session hash
- end-of-flight summary

### 8.2 Test-Only Logging

Test-only or sampled:

- full JSON trace export
- verbose per-frame diagnostics
- engineering-only replay detail

### 8.3 Why This Distinction Matters

The proof log is compact and suitable for routine airborne use.

The full trace is valuable for development and red-team analysis, but it should
not be the default always-on airborne behavior because it increases storage
load and I/O complexity without providing proportional value for every sortie.

## 9. Cybersecurity and Operational Containment

### 9.1 Airborne Prototype Security Posture

For the first airborne prototype, the system should be treated as:

- an onboard evaluation payload
- running on isolated companion-computer software
- with no authority to command flight mode changes
- with controlled access to logs and configuration

### 9.2 Required Hardening Before Field Demo

The Linux companion deployment should include:

- read-only application image or controlled deployment package
- service supervision
- startup self-test
- bounded logging behavior
- configuration checksum or signed config package
- clear separation between telemetry ingest and proof-log write paths

### 9.3 What Is Deferred

Deferred until later phases:

- HSM-backed keys
- secure boot chain integration
- remote attestation
- inline flight-controller command authority

## 10. Failure Philosophy

### 10.1 In Prototype Flights

If RTVLAS fails, the aircraft must continue flying normally.

That means:

- no RTVLAS output may be required for flight control
- loss of RTVLAS process must not alter autopilot authority
- watchdog restart of RTVLAS is acceptable
- proof gaps should be reported, not hidden

### 10.2 In Early Advisory Mode

Once shadow mode is proven, advisory mode can be enabled:

- GCS alert
- operator-visible trust flag
- logged anomaly reasons
- no automatic control effect

This is the first acceptable step beyond pure observation.

## 11. Integration Phases

### Phase 0: Offline Replay

Purpose:

- prove detector logic and logging on recorded logs

Status:

- already implemented in current repo

### Phase 1: HIL Companion Integration

Purpose:

- prove real-time ingest and timing behavior against a real autopilot

Output:

- real telemetry mapped into `RtvlasFrameInput`

### Phase 2: Ground / Tether / Captive Tests

Purpose:

- prove airborne packaging, startup, link robustness, and log integrity

### Phase 3: Shadow Flights

Purpose:

- collect airborne nominal and degraded-condition data with zero flight
  authority

### Phase 4: Advisory Mode

Purpose:

- provide real-time integrity status to operator / GCS

### Phase 5: Candidate Future Tight Coupling

Purpose:

- only after sponsor approval, safety review, and demonstrated low false
  positive behavior

## 12. Phase-Entry Criteria

Before Phase 1 HIL:

- stable frame adapter
- reproducible replay parity between offline and HIL
- proof log verified
- watchdog and service management present

Before Phase 3 Shadow Flight:

- no critical stability issues in HIL
- nominal flight logs stay materially quiet
- bounded CPU and storage behavior confirmed
- companion-computer loss confirmed to be non-flight-critical

Before Advisory Mode:

- false-positive characterization complete
- operator display defined
- human factors reviewed
- sponsor approval obtained

## 13. Recommended First Build Target

The recommended first real-UAV deployment target is:

- Blue UAS / sponsor-approved surrogate airframe
- PX4 / ArduPilot-class autopilot or equivalent test avionics
- ARM Linux companion computer
- RTVLAS in shadow mode
- proof logging always on
- full trace sampled or engineering-only

That configuration gives the fastest credible path from lab prototype to
airborne government review evidence.

## 14. Success Criteria

This integration architecture is successful when RTVLAS can:

- boot and run stably onboard a real UAV prototype
- ingest live telemetry continuously through full sorties
- remain quiet on nominal sorties
- preserve a valid proof chain through flight
- detect replayed or injected integrity faults during controlled evaluation
- produce evidence packages suitable for post-flight government review

## 15. Summary

The correct first deployment architecture for RTVLAS is not inline flight
control integration. It is a **Rust-based companion-computer integrity service
running in shadow mode on a government-acceptable surrogate UAV platform**.

That is the lowest-risk, highest-credibility, fastest path to real-aircraft
evidence.

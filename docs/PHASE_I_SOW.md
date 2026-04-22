# RTVLAS Phase I Statement of Work

## Title

**Phase I Statement of Work: Companion-Computer Sensor-Integrity Verification
for Contested UAV Navigation**

## 1. Objective

The objective of Phase I is to transition RTVLAS from an offline research
prototype into a real-UAV prototype capability suitable for government
evaluation on a surrogate aircraft.

Phase I will not attempt flight-critical command authority. Instead, it will
retire the highest-value technical and integration risks by delivering:

- a real-time companion-computer implementation
- hardware-in-the-loop replay validation
- real-aircraft shadow-mode demonstration
- a signed forensic evidence pipeline suitable for evaluator review

## 2. Technical Goal

By the end of Phase I, RTVLAS will operate as a **shadow-mode onboard integrity
service** on a sponsor-approved UAV prototype and will:

- ingest live telemetry
- compute trust, health, and temporal status in real time
- log signed proof artifacts
- remain quiet on nominal sorties
- produce interpretable evidence under controlled stress conditions

## 3. Scope

Phase I includes:

- Rust refactor into deployable companion-computer architecture
- telemetry ingest path from PX4 / ArduPilot-class autopilot telemetry
- HIL validation
- shadow-mode airborne prototype
- proof-log and trace evidence package

Phase I excludes:

- flight-control authority
- production certification
- secure-element / HSM integration
- operational military platform deployment
- complete multi-domain sensor fusion beyond the current low-dimensional path

## 4. Task 1: Refactor RTVLAS Into Deployable Core + Agent Architecture

### Objective

Separate the portable low-compute detector from research-only host runtime
behavior.

### Work

- extract `rtvlas-core`
- isolate all file I/O and host runtime logic into `rtvlas-agent`
- preserve stable C ABI surface
- maintain offline replay support

### Deliverables

- refactored Rust package structure
- updated technical specification
- unit-test parity report

### Exit Criteria

- per-frame hot path is heap-free
- logging removed from core
- benchmark parity with pre-refactor reference outputs

## 5. Task 2: Build Live Telemetry Ingest Path

### Objective

Create a real-time telemetry bridge from autopilot outputs into RTVLAS.

### Work

- define frame-mapping contract from live autopilot telemetry into
  `RtvlasFrameInput`
- implement MAVLink-based ingest path for PX4 / ArduPilot-class replay or live
  telemetry
- normalize timestamps, GPS state, inertial state, and quality metrics

### Deliverables

- live telemetry bridge implementation
- ingest validation report
- telemetry mapping document

### Exit Criteria

- continuous frame ingest on HIL replay
- correct timestamp behavior
- no unrecoverable transport stalls

## 6. Task 3: Hardware-In-The-Loop Validation

### Objective

Validate runtime behavior with real autopilot hardware and companion compute.

### Work

- deploy companion-computer build
- run replay scenarios through real telemetry interfaces
- measure CPU, memory, and storage usage
- compare outputs against offline ground-truth runs

### Deliverables

- HIL validation report
- runtime resource characterization
- replay parity analysis

### Exit Criteria

- stable operation through full replay campaigns
- bounded resource use
- output parity within predefined tolerances

## 7. Task 4: Shadow-Mode Flight Demonstration

### Objective

Demonstrate RTVLAS running onboard a real UAV prototype in shadow mode.

### Work

- install RTVLAS agent on a sponsor-approved surrogate UAV
- execute nominal flight sorties
- collect proof logs and traces
- characterize false positives and trust behavior

### Deliverables

- flight-test plan
- flight campaign summary
- airborne proof and trace package
- nominal false-positive characterization

### Exit Criteria

- stable airborne operation
- no sustained false rejects on nominal sorties
- valid proof-log chain across sorties

## 8. Task 5: Controlled Integrity Stress Evaluation

### Objective

Demonstrate interpretable RTVLAS behavior under approved degraded-condition or
replay-driven stress cases.

### Work

- execute controlled stress scenarios in approved environments
- evaluate trust erosion and alert timing
- compare airborne results against replay predictions

### Deliverables

- degraded-condition evaluation report
- trust and alert behavior analysis
- recommended threshold retuning actions

### Exit Criteria

- detector behavior is explainable
- nominal and degraded behavior remain separable
- advisory-readiness assessment completed

## 9. Task 6: Transition and Government Evidence Package

### Objective

Package RTVLAS for sponsor review and Phase II decision support.

### Work

- produce technical spec updates
- produce integration architecture package
- produce final scorecard
- produce operator / evaluator review guide

### Deliverables

- final Phase I technical report
- updated architecture docs
- reproducible evidence bundle
- Phase II transition roadmap

## 10. Program Schedule

Recommended notional Phase I schedule:

### Month 1

- architecture refactor kickoff
- core / agent boundary definition
- telemetry mapping definition

### Month 2

- live ingest implementation
- HIL setup
- baseline replay parity tests

### Month 3

- HIL campaign complete
- resource characterization
- shadow-flight readiness review

### Month 4

- nominal shadow flights
- proof-log validation
- threshold tuning

### Month 5

- controlled stress evaluation
- false-positive characterization
- advisory-readiness assessment

### Month 6

- final report
- transition package
- Phase II scope definition

## 11. Success Metrics

Phase I should be considered technically successful if RTVLAS demonstrates:

- stable real-time onboard operation on a surrogate UAV
- valid proof-log chain across HIL and flight sorties
- quiet behavior on nominal flights
- interpretable trust and alert behavior under controlled stress
- bounded compute and storage use consistent with companion-computer
  deployment

## 12. Government Value at Phase I Completion

At completion of Phase I, the government should receive:

- a working onboard shadow-mode integrity service
- an evidence package showing how RTVLAS behaves in real air
- a clearer understanding of operational utility and residual risk
- a low-risk path to Phase II advisory-mode expansion

## 13. Phase II Entry Recommendation

Recommended Phase II entry conditions:

- successful HIL validation
- successful nominal shadow flights
- stable companion-computer deployment
- evidence package accepted by sponsor as technically credible

## 14. Summary

The correct Phase I scope is not “deploy RTVLAS operationally.”

The correct Phase I scope is:

- make RTVLAS airborne
- keep it safe
- keep it low compute
- prove it onboard
- produce signed evidence
- retire the integration risk that prevents transition

That is the shortest path from the current repo to a real government prototype.

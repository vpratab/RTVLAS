# DAF26BZ01-NV008 Package

This folder is the government-facing package for `DAF26BZ01-NV008 Runtime Assured Autonomy`.

## Fastest Read Path

### Program manager

1. [EXECUTIVE_SUMMARY.md](./EXECUTIVE_SUMMARY.md)
2. [QUAD_CHART.md](./QUAD_CHART.md)
3. [TOPIC_ALIGNMENT.md](./TOPIC_ALIGNMENT.md)

### Technical reviewer

1. [VOLUME_2_DRAFT.md](./VOLUME_2_DRAFT.md)
2. [EVIDENCE_TRACEABILITY.md](./EVIDENCE_TRACEABILITY.md)
3. [../native/docs/TECHNICAL_SPEC.md](../native/docs/TECHNICAL_SPEC.md)

### Validation reviewer

1. [../evidence/scorecard.json](../evidence/scorecard.json)
2. [../evidence/benchmark_summary.json](../evidence/benchmark_summary.json)
3. [REVIEWER_GUIDE.md](./REVIEWER_GUIDE.md)

## Topic Snapshot

Official source: [DAF_26.BZ_R1_PH I.pdf](../reference/DAF_26.BZ_R1_PH%20I.pdf)

- Topic: `DAF26BZ01-NV008`
- Title: `Runtime Assured Autonomy`
- Component technology priority area: `Trusted AI and Autonomy`
- Projected CMMC requirement: `Level 2 (Self)`
- Export control note: `ITAR / EAR restricted`
- Phase I award maximum: `$300,000`
- Phase I award maximum duration: `6 months`
- Technical volume page/slide limit: `20`

The topic asks for a Phase I feasibility effort that defines an RTAA architecture, the component interfaces, communication pathways, required sensor suites, fault-determination logic, mitigation logic, use cases, risks, and a Phase II technology plan. The relevant source text is on pages `14-18` of the DAF topic PDF. The Phase I award ceiling, duration, and page limit are on page `8`. The DAF submission instructions relevant to Volume 2 and the draft SOW outline are on pages `2-3`.

## What RTVLAS Contributes To NV008

RTVLAS is a runtime verification layer for autonomy-adjacent telemetry and sensor-integrity decisions. In NV008 terms, it is most defensible as the `fault detection and isolation` plus `runtime evidence` path, with a research-stage mitigation supervisor around it.

Current repo strengths against the topic:

- real-time, low-compute runtime monitoring in Rust
- black-box monitoring of navigation and timing consistency
- temporal integrity monitoring for replay, delay, and shift attacks
- attested proof logs with HMAC-SHA256 event signatures
- replay, benchmark, and trace tooling for government review
- C ABI and MAVLink-adjacent ingest path for surrogate platform integration

Current repo boundaries:

- not flight-certified
- not yet integrated with a government autonomy stack
- mitigation is research-grade and advisory, not flight-control authority
- hardware-in-the-loop and flight validation remain future work

## Package Logic

This package is structured to answer four reviewer questions quickly:

1. Does the topic fit? Use [TOPIC_ALIGNMENT.md](./TOPIC_ALIGNMENT.md).
2. Is there real implementation? Use [../native/README.md](../native/README.md) and [../native/src/engine.rs](../native/src/engine.rs).
3. Is there current evidence? Use [../evidence/](../evidence/).
4. Is there a credible Phase I path? Use [PHASE_I_SOW.md](./PHASE_I_SOW.md) and [PHASE_I_EXECUTION_PLAN.md](./PHASE_I_EXECUTION_PLAN.md).

## Start Here

1. Read [TOPIC_ALIGNMENT.md](./TOPIC_ALIGNMENT.md).
2. Read [PROPOSAL_CHECKLIST.md](./PROPOSAL_CHECKLIST.md).
3. Run [`../scripts/prepare_nv008_package.sh`](../scripts/prepare_nv008_package.sh) to rebuild the evidence bundle from this repo.
4. Review the current artifacts under [`../evidence/`](../evidence/).

## Package Contents

- [TOPIC_ALIGNMENT.md](./TOPIC_ALIGNMENT.md): line-by-line mapping from NV008 ask to RTVLAS evidence and gaps
- [PROPOSAL_CHECKLIST.md](./PROPOSAL_CHECKLIST.md): what must be present in a Phase I submission
- [EVIDENCE_TRACEABILITY.md](./EVIDENCE_TRACEABILITY.md): claim-to-artifact map
- [PHASE_I_EXECUTION_PLAN.md](./PHASE_I_EXECUTION_PLAN.md): six-month plan tuned to the topic
- [VOLUME_2_DRAFT.md](./VOLUME_2_DRAFT.md): proposal-grade technical volume draft
- [QUAD_CHART.md](./QUAD_CHART.md): concise reviewer summary

## Supporting Repo Documents

- [EXECUTIVE_SUMMARY.md](./EXECUTIVE_SUMMARY.md)
- [PHASE_I_SOW.md](./PHASE_I_SOW.md)
- [REAL_UAV_INTEGRATION_ARCHITECTURE.md](./REAL_UAV_INTEGRATION_ARCHITECTURE.md)
- [SHADOW_MODE_FLIGHT_TEST_PLAN.md](./SHADOW_MODE_FLIGHT_TEST_PLAN.md)
- [REVIEWER_GUIDE.md](./REVIEWER_GUIDE.md)
- [../native/docs/TECHNICAL_SPEC.md](../native/docs/TECHNICAL_SPEC.md)

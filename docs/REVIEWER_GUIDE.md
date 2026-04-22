# RTVLAS Reviewer Guide

## What This Package Is

This repository is a reviewer-oriented export of the RTVLAS research prototype,
framed for `DAF26BZ01-NV008 Runtime Assured Autonomy`.

It contains only the material needed to evaluate three things:

- the proposal story in `docs/`
- the native implementation in `native/`
- the current reproducible results in `evidence/`

## What RTVLAS Proves In Its Current Form

The current package supports a narrow but defensible claim:

> RTVLAS is a low-compute runtime assurance prototype that can detect sustained
> navigation, timing, and command-feasibility faults, then emit signed
> forensic evidence explaining when and why the fault was declared.

The package does not claim certified flight authority or operational fielding.

## Repository Layout

- `docs/`: topic alignment, proposal draft material, integration plan, and reviewer notes
- `native/`: Rust core, C ABI, C++ validator, scripts, and the native technical specification
- `evidence/`: committed scorecards, traces, proof logs, and benchmark artifacts
- `reference/`: the source topic PDF used to build the package

## Quick Reviewer Path

If you only have a few minutes:

1. Read `docs/TOPIC_ALIGNMENT.md`.
2. Read `docs/QUAD_CHART.md`.
3. Read `docs/VOLUME_2_DRAFT.md`.
4. Open `evidence/scorecard.json`.
5. Inspect `evidence/spoofed_trace.json`.

If you want to regenerate the evidence from source:

```bash
./scripts/prepare_nv008_package.sh
```

## Suggested Detailed Review Flow

1. Start with `docs/README.md` for topic framing and package scope.
2. Use `docs/PROPOSAL_CHECKLIST.md` to compare the package against the DAF Phase I ask.
3. Open `evidence/scorecard.json` to confirm the current scenario results.
4. Open `evidence/benchmark_summary.json` to inspect host-side runtime cost.
5. Open `evidence/spoofed_trace.json` or `evidence/corridor_breach_trace.json` to inspect per-frame engine reasoning.
6. Use `native/docs/TECHNICAL_SPEC.md` to verify the math, FFI surface, and proof-log format.

## Current Evidence Snapshot

The current committed evidence supports these package-level statements:

- nominal case stays clean
- spoofed and intermittent attacks are detected quickly
- jammed-then-spoofed, stealth drift, and time-shift scenarios are detected
- infeasible command and corridor-breach scenarios are detected
- reject events are recorded in `RTVPROOF` binary logs with `HMAC-SHA256` signatures

All of these are research-stage replay results, not operational certification claims.

## What A Reviewer Should Conclude

Reasonable conclusion:

- the technical thesis is coherent
- the project includes a real native implementation, not slides only
- the evidence path is reproducible and auditable
- the Phase I story is credible for a runtime assurance feasibility effort

Unreasonable conclusion:

- that RTVLAS is already ready for flight release
- that RTVLAS has completed HIL or surrogate aircraft testing
- that the current package proves complete autonomy assurance across all fault classes

## Best Next Steps After Review

- run HIL replay on PX4 or ArduPilot companion-compute hardware
- integrate richer onboard sensor channels into the consensus window
- harden the mitigation supervisor interface from advisory to controlled reversion logic
- perform red-team testing with recorded real flight and attack logs

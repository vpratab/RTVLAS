# RTVLAS Executive Summary

## What RTVLAS Is

RTVLAS is a runtime assurance prototype for autonomous systems operating in
contested, degraded, or misleading sensor environments. Its purpose is not to
replace the flight stack. Its purpose is to watch the platform in operation and
decide when the platform's reported telemetry becomes untrustworthy.

In the current package, RTVLAS focuses on three classes of autonomy-relevant
fault:

- navigation inconsistency
- temporal inconsistency
- command-feasibility inconsistency

The implementation is intentionally lightweight. The core logic is written in
Rust, uses fixed-size per-frame structures, and is designed around low-compute
checks instead of model-heavy inference.

## What Problem It Solves

Autonomous systems often assume the telemetry they consume is honest. In
practice, that assumption fails in several ways:

- GPS can be carried off without an obvious one-frame jump
- clocks can drift or be shifted, breaking trust in timing relationships
- autonomy outputs can be infeasible or unsafe even when raw sensors appear calm

Most systems either continue operating on bad information or switch to a backup
mode without producing a clear forensic record of why trust was lost. RTVLAS is
designed to fill that gap.

## What Makes It Different

RTVLAS combines runtime fault declaration with evidentiary output.

It does not only produce a verdict. It also produces:

- a trust score
- a health mask
- a temporal integrity status
- a signed `RTVPROOF` binary log for reject events
- a full per-frame trace for technical review

That combination matters for SBIR evaluation because it makes the package
inspectable. A reviewer can see the math, rerun the evaluation, and inspect the
resulting evidence without relying on marketing claims.

## How The Current Prototype Works

For each frame, RTVLAS evaluates a rolling window of recent residual behavior.
It uses that window to distinguish sustained faults from one-frame glitches.

At the same time, it monitors clock behavior using a fixed-point temporal skew
check. That allows it to raise a temporal fault even when position appears
nominal.

It also evaluates whether the commanded platform behavior is feasible and
whether the platform remains inside its intended motion corridor. That matters
for `Runtime Assured Autonomy` because not all autonomy faults begin as obvious
sensor spoofing events.

## What This Package Demonstrates Today

The committed evidence in this repository shows:

- spoofed carry-off detection in `3` frames
- jammed-then-spoofed detection in `33` frames
- time-shift detection in `55` frames
- infeasible-command detection in `1` frame
- corridor-breach detection in `6` frames
- signed proof logs with `VALID` HMAC status

Representative attack-path runtime is below `0.05 ms/frame` in the current
committed scorecard, and representative host-side benchmark cases are near
`0.02 ms/frame` for the strongest non-nominal scenarios.

These are research-stage replay results. They are not certification or flight
release claims.

## Why It Fits NV008

`DAF26BZ01-NV008 Runtime Assured Autonomy` is fundamentally about watching
autonomy in operation, determining when it is no longer behaving acceptably, and
triggering safer supervisory behavior.

RTVLAS aligns best as:

- a runtime fault-determination layer
- a trust and evidence layer
- a bridge between anomaly detection and mitigation supervision

It does not yet claim full mitigation authority. That is the right Phase I
posture. The current package is strongest as a feasibility demonstration that
proves the monitoring, evidence, and interface pieces can be built and reviewed
today.

## What A Government Reviewer Should Conclude

The correct conclusion is not that RTVLAS is already deployable.

The correct conclusion is:

- the technical concept is coherent
- the implementation is real
- the evaluation path is reproducible
- the package contains evidence, not just narrative
- the project is credible for Phase I maturation into a formal runtime
  assured-autonomy supervisor

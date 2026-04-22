# RTVLAS Research CONOPS

## Purpose

This concept of operations defines the research use of RTVLAS as an offline sensor-integrity validation layer. The package is intended for synthetic evaluation, recorded-log replay, and reviewer-facing technical demonstrations. It is not a flight-control component and does not issue navigation or vehicle commands.

## Mission Context

RTVLAS observes reported vehicle state from multiple recorded sensor domains and evaluates whether the resulting platform motion remains physically self-consistent. When the reported navigation solution diverges from inertial evidence, RTVLAS:

- raises a frame-level integrity verdict
- signs the decision trail with an HMAC chain
- generates a simulated dead-reckoning fallback path for forensic comparison

The simulated recovery path is analytical only. It exists to demonstrate maintained situational awareness after navigation degradation in a research environment.

## Testing Assumptions

- Recorded inputs are replayed from CSV, binary test logs, or offline MAVLink logs.
- The inertial velocity stream is treated as the best available truth proxy during spoof periods.
- The last accepted GPS fix is the seed state for simulated recovery.
- Timing is derived from frame timestamps already present in the log.
- MAVLink replay currently targets `GLOBAL_POSITION_INT` and `RAW_IMU` only.

## Red-Team Attack Models

### GPS Drift / Carry-Off

The reported GPS position gradually separates from the inertial trajectory while the underlying vehicle velocity remains smooth and unchanged.

Expected defense:

- residual growth between GPS and inertial motion
- rising window variance and risk score
- transition from `FLAG` to sustained `REJECT`
- proof-log entries for each rejected frame

### Intermittent Spoof

Spoofing appears in short bursts separated by nominal-looking periods. This tests whether the windowed solver rejects sustained anomalies without overreacting to isolated glitches.

Expected defense:

- `FLAG` during short disturbance periods
- `REJECT` only once the rolling window shows persistent inconsistency
- lower false-positive rate on nominal frames immediately before and after a burst

### Jammed-Then-Spoofed

The GPS stream first drops out entirely, then returns with a false trajectory offset from inertial motion.

Expected defense:

- health mask clears the GPS-active bit during the jammed period
- recovery simulation remains dormant until reject evidence is sustained
- once spoofing is sustained, the simulated recovery path extrapolates from the last accepted fix
- survival time is measured as the duration that the simulated recovery path remains within 5 meters of the inertial truth path

## Successful Defense Criteria

A scenario is considered successfully defended in this research package when all of the following hold:

- nominal replay produces zero rejected frames
- attack replay produces at least one sustained reject after attack onset
- the proof log remains structurally valid and signed
- the trace export explains the decision with rolling residual mean, variance, and threshold values
- for jammed/spoofed scenarios, the recovery estimate remains within 5 meters of the truth proxy for a measurable survival interval

## Operational Envelope for Research Claims

The current prototype is statistically tuned for small-UAS-like replay conditions:

- nominal forward speed up to 40 m/s
- moderate maneuver rates consistent with the default platform limits
- frame cadence around 10 Hz
- GPS and inertial timing aligned within a single frame interval

Outside this envelope, replay metrics may still be useful qualitatively, but the threshold and survival-time claims should be revalidated.

## Review Workflow

1. Generate synthetic datasets with `native/tools/gen_flight_data.py`.
2. Run `native/scripts/evaluate_all.sh` to rebuild, replay, and score every scenario.
3. Inspect proof logs and trace exports in `native/out/evaluation`.
4. Use `native/tools/dashboard.py` to compare reported GPS, inertial truth, and simulated recovery visually.

# SPDX-License-Identifier: Apache-2.0
#
# Copyright (c) 2025 RTVLAS contributors

# RTVLAS Native Research Prototype Technical Specification

## 1. Scope

This document specifies the native RTVLAS research prototype contained in
`native/`.

The prototype is a fixed-struct, low-compute verification layer intended for
research evaluation. It is not a flight-certified or operationally fielded
system.

## 2. Architecture Summary

The native stack consists of:

- A Rust verification core in `src/`
- A C ABI in `include/rtvlas_native.h`
- A C++ telemetry harness and validator in `cpp/src/`
- Python tooling for dataset generation, forensic playback, and evaluation

The engine performs:

1. Per-frame residual construction across sensor domains
2. Replay scoring via rolling fixed-size windows
3. Windowed consensus over recent residual peaks
4. HMAC-based attestation chain generation
5. Binary proof-log emission for reject events
6. Optional full-frame trace export for forensic analysis

## 3. Windowed Consensus Mathematics

Let `r_t` denote the normalized residual peak at frame `t`.

For a rolling window of size `n = 5`, the engine computes the rolling mean:

`mu_t = (1 / n) * sum_(i=t-n+1)^t r_i`

and the rolling variance:

`Var_t = (1 / n) * sum_(i=t-n+1)^t (r_i - mu_t)^2`

The implementation uses the fixed-window sample-variance approximation already
embedded in the Rust `FixedWindow` utility, and derives a dynamic threshold:

`tau_t = 0.004 + 0.018 * mu_t + 0.012 * rho_t`

where `rho_t` is the rolling mean replay score.

Consensus reject condition:

- Window is fully populated
- `Var_t > tau_t`
- and either:
  - `mu_t > 0.28`, or
  - at least 3 major violations occurred inside the window

This suppresses single-frame glitches while preserving sensitivity to sustained
or bursty spoofing patterns.

## 4. FFI Header Surface

Primary public ABI is defined in:

- `native/include/rtvlas_native.h`

Core exported calls:

- `rtvlas_engine_create`
- `rtvlas_engine_destroy`
- `rtvlas_default_limits`
- `rtvlas_api_version`
- `rtvlas_get_version_info`
- `rtvlas_get_build_metadata`
- `rtvlas_engine_set_proof_log_path`
- `rtvlas_engine_set_trace_export_path`
- `rtvlas_engine_process`
- `rtvlas_engine_get_session_hash`
- `rtvlas_engine_get_trust_score`
- `rtvlas_engine_get_health`

Key structs:

- `RtvlasFrameInput`
- `RtvlasFrameOutput`
- `RtvlasPlatformLimits`
- `RtvlasVersionInfo`
- `RtvlasBuildMetadata`

## 5. Binary Proof Log Format

Proof logs are written with the `RTVPROOF` header and one signed record per
`REJECT` or `BLACKOUT` event.

Header:

- Bytes `0..7`: ASCII magic `RTVPROOF`
- Bytes `8..11`: little-endian `u32` version number, currently `1`

Record size: `44` bytes

Record layout:

- Bytes `0..7`: `u64 frame_id`
- Bytes `8..11`: `f32 residual_score`
- Bytes `12..43`: `u8[32] event_hmac`

The `event_hmac` is computed as:

`HMAC_SHA256(chain_key, "proof_event_v1" || session_hash || frame_id || residual_score || decision)`

## 6. Health Mask Definition

The `rtvlas_engine_get_health` call returns a `u32` bitmask.

Bit definitions:

- `BIT 0` (`0x01`): GPS active
- `BIT 1` (`0x02`): IMU active
- `BIT 2` (`0x04`): HMAC chain valid
- `BIT 3` (`0x08`): Consensus stable

Interpretation:

- `0x0F` indicates nominal state with GPS, IMU, attestation, and stable
  consensus active simultaneously.

## 7. Trace Export

When enabled, trace export writes one JSON object per frame into a JSON array.

Trace fields include:

- `frame_id`
- `timestamp_micros`
- `decision`
- `trust_score`
- `risk_score`
- `residual_peak`
- `rolling_mean_residual`
- `window_variance`
- `dynamic_threshold`
- `replay_score`
- `health_mask`
- `attestation_heartbeat`

This trace is intended for forensic playback and evaluator inspection.

## 8. Security Analysis

### 8.1 Attestation Chain

For every processed frame the engine computes:

`H_t = HMAC_SHA256(K, H_(t-1) || frame_fields || decision_fields)`

where:

- `K` is the engine chain key
- `H_(t-1)` is the previous session hash
- `frame_fields` include timestamp, frame ID, validity mask, position, velocity
- `decision_fields` include decision, anomaly mask, violation mask, and risk

Any change to an earlier frame changes `H_t` and every subsequent hash.

### 8.2 Why This Prevents Silent Log Tampering

An attacker modifying a stored proof or trace after the fact must either:

- know the HMAC key and recompute all subsequent records, or
- accept that the proof chain will no longer validate against the reported
  session hash and event signatures

Because each proof event is derived from the current session hash, individual
event records are not independently forgeable without knowledge of the same key
material that protects the session chain.

### 8.3 Limits

This is a research prototype:

- keys are software-resident
- no HSM or secure enclave is used
- no remote attestation is implemented

Therefore the prototype demonstrates tamper evidence and traceability, not a
complete operational trust anchor.

# Reviewer Evidence

This directory contains the committed outputs used in the current reviewer package.

## Current Snapshot

The evidence currently committed in this repository supports the following
research-stage statements:

| Scenario | Detection latency | Avg runtime | HMAC status |
| --- | ---: | ---: | --- |
| `spoofed` | `3 frames` | `0.045 ms/frame` | `VALID` |
| `jammed_then_spoofed` | `33 frames` | `0.039 ms/frame` | `VALID` |
| `time_shift` | `55 frames` | `0.039 ms/frame` | `VALID` |
| `infeasible_command` | `1 frame` | `0.037 ms/frame` | `VALID` |
| `corridor_breach` | `6 frames` | `0.040 ms/frame` | `VALID` |

## Primary Files

- `scorecard.json`: scenario-by-scenario detection summary
- `benchmark_summary.json`: host-side runtime benchmark summary
- `*_trace.json`: per-frame forensic traces from representative scenarios
- `*_proof.bin`: `RTVPROOF` binary event logs with `HMAC-SHA256` signatures
- `*_validator.log`: validator console output for representative scenarios
- `manifest.json`: package-level pointer file written by `scripts/prepare_nv008_package.sh`

## Suggested Inspection Order

1. `scorecard.json`
2. `benchmark_summary.json`
3. `spoofed_trace.json`
4. `infeasible_command_trace.json`
5. `spoofed_proof.bin`

## Interpretation Notes

- `scorecard.json` is the best single summary of current scenario performance
- `benchmark_summary.json` is a host benchmark, not a target-flight-computer claim
- `*_trace.json` files are the best way to inspect why a verdict was produced
- `*_proof.bin` files demonstrate the signed `RTVPROOF` event format
- all numbers in this directory should be treated as research evidence, not certification evidence

To refresh this directory from source, run:

```bash
./scripts/prepare_nv008_package.sh
```

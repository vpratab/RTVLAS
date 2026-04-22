# Reviewer Evidence

This directory contains the committed outputs used in the current reviewer package.

Primary files:

- `scorecard.json`: scenario-by-scenario detection summary
- `benchmark_summary.json`: host-side runtime benchmark summary
- `*_trace.json`: per-frame forensic traces from representative scenarios
- `*_proof.bin`: `RTVPROOF` binary event logs with `HMAC-SHA256` signatures
- `*_validator.log`: validator console output for representative scenarios
- `manifest.json`: package-level pointer file written by `scripts/prepare_nv008_package.sh`

To refresh this directory from source, run:

```bash
./scripts/prepare_nv008_package.sh
```

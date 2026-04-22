# RTVLAS Reviewer Package

This repository is a clean reviewer package for `DAF26BZ01-NV008 Runtime Assured Autonomy`.

It is organized around one evaluation path:

- `docs/`: proposal-facing material aligned to the DAF topic
- `native/`: the Rust core, C ABI, C++ validator, and replay tooling
- `evidence/`: committed scorecards, proof logs, traces, and benchmark outputs
- `reference/`: the topic PDF used to build the package narrative

## Primary Entry Point

From the repository root:

```bash
./scripts/prepare_nv008_package.sh
```

That command rebuilds the native evaluator, reruns the benchmark suite, and refreshes the committed artifacts under `evidence/`.

## Open First

1. `docs/README.md`
2. `docs/TOPIC_ALIGNMENT.md`
3. `docs/VOLUME_2_DRAFT.md`
4. `evidence/scorecard.json`
5. `native/docs/TECHNICAL_SPEC.md`

## Current Package Position

This is a research prototype and reviewer bundle, not a flight-certified product.

What it does show:

- a real native runtime-assurance implementation in Rust and C++
- fixed-struct, low-compute per-frame analysis
- signed binary proof logging with `HMAC-SHA256`
- reproducible scenario scorecards for spoofing, timing, and command-feasibility faults
- a clear path from prototype evidence to Phase I work scope

What it does not claim:

- flight release authority
- completed hardware-in-the-loop validation
- certification or operational deployment

## Quick Build Notes

- Rust toolchain available through `$HOME/.cargo/env`
- CMake 3.22 or newer
- Python 3 for the dataset, evidence, and dashboard tooling

## License

Source files in this package are provided under Apache 2.0. See `LICENSE`.

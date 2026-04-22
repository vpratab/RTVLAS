#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Copyright (c) 2025 RTVLAS contributors

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TOOLS_DIR="${ROOT_DIR}/tools"
OUT_DIR="${ROOT_DIR}/out/benchmarks"
MANIFEST="${ROOT_DIR}/Cargo.toml"
AGENT="${ROOT_DIR}/target/release/rtvlas_agent"

mkdir -p "${OUT_DIR}"

. "${HOME}/.cargo/env"

printf '== RTVLAS Agent Benchmark ==\n'
printf 'workspace: %s\n' "${ROOT_DIR}"

python3 "${TOOLS_DIR}/gen_flight_data.py" >/dev/null
cargo build --manifest-path "${MANIFEST}" --release >/dev/null

python3 - "${AGENT}" "${TOOLS_DIR}" "${OUT_DIR}" <<'PY'
import json
import platform
import subprocess
import sys
import time
from pathlib import Path

agent = Path(sys.argv[1])
tools_dir = Path(sys.argv[2])
out_dir = Path(sys.argv[3])
out_dir.mkdir(parents=True, exist_ok=True)

scenarios = [
    ("nominal", tools_dir / "nominal_flight.csv"),
    ("spoofed", tools_dir / "spoofed_flight.csv"),
    ("time_shift", tools_dir / "time_shift.csv"),
    ("infeasible_command", tools_dir / "infeasible_command.csv"),
]

def detect_cpu_hz() -> int:
    commands = [
        ["sysctl", "-n", "hw.cpufrequency"],
        ["sysctl", "-n", "hw.cpufrequency_max"],
    ]
    for command in commands:
        try:
            output = subprocess.check_output(command, text=True).strip()
            value = int(output)
            if value > 0:
                return value
        except Exception:
            pass
    return 1_800_000_000

cpu_hz = detect_cpu_hz()
results = []

for name, dataset in scenarios:
    command = [
        str(agent),
        "--input-log",
        str(dataset),
        "--no-sleep",
    ]
    started = time.perf_counter()
    completed = subprocess.run(command, capture_output=True, text=True, check=True)
    elapsed_ms = (time.perf_counter() - started) * 1000.0
    log_path = out_dir / f"{name}_agent_benchmark.log"
    log_path.write_text(completed.stdout)

    frames = None
    first_reject = "none"
    final_trust = None
    for line in completed.stdout.splitlines():
        if line.startswith("summary.frames="):
            frames = int(line.split("=", 1)[1])
        elif line.startswith("summary.first_reject_frame="):
            first_reject = line.split("=", 1)[1]
        elif line.startswith("summary.final_trust="):
            final_trust = float(line.split("=", 1)[1])

    if frames is None or final_trust is None:
        raise RuntimeError(f"failed to parse agent output for {name}")

    ms_per_frame = elapsed_ms / max(frames, 1)
    cycles_per_frame = ms_per_frame * cpu_hz / 1000.0
    fps = 1000.0 / ms_per_frame if ms_per_frame > 0 else 0.0
    results.append(
        {
            "scenario": name,
            "frames": frames,
            "elapsed_ms": elapsed_ms,
            "ms_per_frame": ms_per_frame,
            "fps": fps,
            "cycles_per_frame": int(cycles_per_frame),
            "first_reject": first_reject,
            "final_trust": final_trust,
            "log": str(Path("out/benchmarks") / log_path.name),
        }
    )

summary = {
    "host": platform.platform(),
    "machine": platform.machine(),
    "processor": platform.processor(),
    "cpu_hz_assumed": cpu_hz,
    "results": results,
}
(out_dir / "benchmark_summary.json").write_text(json.dumps(summary, indent=2))

print("")
print("RTVLAS AGENT BENCHMARK")
print(f"Host               : {summary['host']}")
print(f"Machine            : {summary['machine']}")
print(f"CPU Hz Assumed     : {cpu_hz}")
print("")
print(f"{'Scenario':<14}{'Frames':>8}{'Elapsed ms':>14}{'ms/frame':>12}{'FPS':>12}{'Cycles/fr':>14}{'First Reject':>14}{'Trust':>10}")
for result in results:
    print(
        f"{result['scenario']:<14}"
        f"{result['frames']:>8}"
        f"{result['elapsed_ms']:>14.3f}"
        f"{result['ms_per_frame']:>12.4f}"
        f"{result['fps']:>12.1f}"
        f"{result['cycles_per_frame']:>14}"
        f"{result['first_reject']:>14}"
        f"{result['final_trust']:>10.3f}"
    )
print("")
print("Artifacts          : out/benchmarks")
print("Note               : host benchmark only; run the same binary on target ARM hardware for deployment-grade numbers.")
PY

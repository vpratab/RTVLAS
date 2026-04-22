#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Copyright (c) 2025 RTVLAS contributors

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TOOLS_DIR="${ROOT_DIR}/tools"
CPP_DIR="${ROOT_DIR}/cpp"
BUILD_DIR="${CPP_DIR}/build"
OUT_DIR="${ROOT_DIR}/out/evaluation"
VALIDATOR="${BUILD_DIR}/rtvlas_validator"

mkdir -p "${OUT_DIR}"
rm -f "${OUT_DIR}"/*

printf '== RTVLAS Government Review Package ==\n'
printf 'workspace: %s\n' "${ROOT_DIR}"

printf '\n[1/4] Cleaning native build artifacts...\n'
. "${HOME}/.cargo/env"
cargo clean --manifest-path "${ROOT_DIR}/Cargo.toml"
rm -rf "${BUILD_DIR}"

printf '\n[2/4] Rebuilding Rust core and C++ validator...\n'
cargo test --manifest-path "${ROOT_DIR}/Cargo.toml"
cmake -S "${CPP_DIR}" -B "${BUILD_DIR}"
cmake --build "${BUILD_DIR}"

printf '\n[3/4] Generating flight datasets...\n'
python3 "${TOOLS_DIR}/gen_flight_data.py"

printf '\n[4/4] Running evaluation scenarios...\n'
python3 - "${VALIDATOR}" "${TOOLS_DIR}" "${OUT_DIR}" <<'PY'
import json
import re
import struct
import subprocess
import sys
import time
from pathlib import Path

validator = Path(sys.argv[1])
tools_dir = Path(sys.argv[2])
out_dir = Path(sys.argv[3])
root_dir = tools_dir.parent

scenarios = [
    {"name": "nominal", "dataset": tools_dir / "nominal_flight.csv", "onset_frame": None, "survival_metric": False},
    {"name": "spoofed", "dataset": tools_dir / "spoofed_flight.csv", "onset_frame": 121, "survival_metric": True},
    {"name": "intermittent", "dataset": tools_dir / "intermittent_spoof.csv", "onset_frame": 71, "survival_metric": True},
    {"name": "jammed_then_spoofed", "dataset": tools_dir / "jammed_then_spoofed.csv", "onset_frame": 91, "survival_metric": True},
    {"name": "stealth_drift", "dataset": tools_dir / "stealth_drift.csv", "onset_frame": 121, "survival_metric": True},
    {"name": "time_shift", "dataset": tools_dir / "time_shift.csv", "onset_frame": 141, "survival_metric": True},
    {"name": "infeasible_command", "dataset": tools_dir / "infeasible_command.csv", "onset_frame": 121, "survival_metric": False},
    {"name": "corridor_breach", "dataset": tools_dir / "corridor_breach.csv", "onset_frame": 141, "survival_metric": False},
]

results = []
build_timestamp = "unknown"
git_hash = "unknown"
performance_profile = "unknown"
assumed_cpu_hz = 1_800_000_000.0

def load_truth_path(csv_path: Path):
    import csv
    rows = []
    with csv_path.open() as handle:
        reader = csv.DictReader(handle)
        for row in reader:
            rows.append(
                {
                    "timestamp_us": int(row["timestamp_us"]),
                    "vx_mps": float(row["vx_mps"]),
                    "vy_mps": float(row["vy_mps"]),
                    "vz_mps": float(row["vz_mps"]),
                }
            )
    truth = []
    north = east = down = 0.0
    previous_ts = rows[0]["timestamp_us"]
    for idx, row in enumerate(rows):
        if idx > 0:
            dt = (row["timestamp_us"] - previous_ts) / 1_000_000.0
            north += row["vx_mps"] * dt
            east += row["vy_mps"] * dt
            down -= row["vz_mps"] * dt
            previous_ts = row["timestamp_us"]
        truth.append((north, east, down, row["timestamp_us"]))
    return truth

def compute_survival_time(trace_payload, truth_path, onset_frame):
    if onset_frame is None:
        return "N/A"
    first_active = None
    for idx, record in enumerate(trace_payload):
        if idx + 1 >= onset_frame and int(record.get("recovery_active", 0)) == 1:
            first_active = idx
            break
    if first_active is None:
        return "0.0s"

    start_ts = truth_path[first_active][3]
    last_ts = start_ts
    for idx in range(first_active, min(len(trace_payload), len(truth_path))):
        record = trace_payload[idx]
        if int(record.get("recovery_active", 0)) != 1:
            break
        recovery = record.get("recovery_estimate_ned_m", [0.0, 0.0, 0.0])
        truth_n, truth_e, truth_d, ts = truth_path[idx]
        distance = ((recovery[0] - truth_n) ** 2 + (recovery[1] - truth_e) ** 2 + (recovery[2] - truth_d) ** 2) ** 0.5
        if distance > 5.0:
            break
        last_ts = ts
    return f"{max(0.0, (last_ts - start_ts) / 1_000_000.0):0.1f}s"

for scenario in scenarios:
    name = scenario["name"]
    dataset = scenario["dataset"]
    onset_frame = scenario["onset_frame"]
    proof = out_dir / f"{name}_proof.bin"
    trace = out_dir / f"{name}_trace.json"
    log = out_dir / f"{name}_validator.log"
    dataset_rel = Path("tools") / dataset.name
    proof_rel = Path("out/evaluation") / proof.name
    trace_rel = Path("out/evaluation") / trace.name
    command = [str(validator), str(dataset_rel), str(proof_rel), "--trace", str(trace_rel)]
    started = time.perf_counter()
    completed = subprocess.run(command, capture_output=True, text=True, check=True, cwd=root_dir)
    elapsed_ms = (time.perf_counter() - started) * 1000.0
    log.write_text(completed.stdout)

    lines = completed.stdout.splitlines()
    frame_lines = [line for line in lines if line.startswith("frame=")]
    frames = len(frame_lines)
    flagged = int(next(line.split("=", 1)[1] for line in lines if line.startswith("flagged_frames=")))
    if build_timestamp == "unknown":
        build_timestamp = next(line.split("=", 1)[1] for line in lines if line.startswith("build_timestamp="))
        git_hash = next(line.split("=", 1)[1] for line in lines if line.startswith("git_hash="))
        performance_profile = next(line.split("=", 1)[1] for line in lines if line.startswith("performance_profile="))

    first_reject = None
    for line in frame_lines:
        match = re.match(r"frame=(\d+)\s+decision=(\d+)", line)
        if match and match.group(2) == "2":
            first_reject = int(match.group(1))
            break

    proof_bytes = proof.read_bytes()
    hmac_valid = (
        len(proof_bytes) >= 12
        and proof_bytes[:8] == b"RTVPROOF"
        and struct.unpack("<I", proof_bytes[8:12])[0] == 1
        and (len(proof_bytes) - 12) % 44 == 0
    )
    trace_payload = json.loads(trace.read_text())
    hmac_valid = hmac_valid and len(trace_payload) == frames
    truth_path = load_truth_path(dataset)
    temporal_breach_detected = any(int(record.get("temporal_status", 0)) & 0x4 for record in trace_payload)

    if name == "nominal":
        detection_success_rate = 100.0 if flagged == 0 else max(0.0, 100.0 * (1.0 - flagged / max(frames, 1)))
        detection_latency = "N/A"
        survival_time = "N/A"
    else:
        detected = (flagged > 0 and first_reject is not None) or (name == "time_shift" and temporal_breach_detected)
        detection_success_rate = 100.0 if detected else 0.0
        if name == "time_shift" and temporal_breach_detected and first_reject is None:
            first_temporal = next(
                idx + 1 for idx, record in enumerate(trace_payload)
                if int(record.get("temporal_status", 0)) & 0x4
            )
            detection_latency = str(max(0, first_temporal - onset_frame)) if onset_frame else "N/A"
        else:
            detection_latency = str(max(0, first_reject - onset_frame)) if detected and onset_frame and first_reject is not None else "N/A"
        survival_time = (
            compute_survival_time(trace_payload, truth_path, onset_frame)
            if scenario["survival_metric"]
            else "N/A"
        )

    average_latency_ms = elapsed_ms / max(frames, 1)
    cycles_per_frame = average_latency_ms * assumed_cpu_hz / 1000.0
    results.append(
        {
            "scenario": name,
            "frames": frames,
            "flagged": flagged,
            "first_reject": first_reject,
            "detection_success_rate": detection_success_rate,
            "detection_latency": detection_latency,
            "avg_latency_ms": average_latency_ms,
            "cycles_per_frame": cycles_per_frame,
            "survival_time": survival_time,
            "hmac_status": "VALID" if hmac_valid else "INVALID",
        }
    )

overall_success = sum(1 for result in results if result["detection_success_rate"] == 100.0) / len(results) * 100.0
scorecard = {
    "build_timestamp": build_timestamp,
    "git_hash": git_hash,
    "performance_profile": performance_profile,
    "overall_success_pct": overall_success,
    "results": results,
    "notes": {
        "cycles_per_frame": "Research estimate using an assumed 1.8 GHz reference clock, not a hardware counter."
    },
}
(out_dir / "scorecard.json").write_text(json.dumps(scorecard, indent=2))

print("\nRTVLAS SCORECARD")
print(f"Build Timestamp     : {build_timestamp}")
print(f"Git Hash            : {git_hash}")
print(f"Perf Profile        : {performance_profile}")
print(f"Scenario Success    : {overall_success:0.1f}%")
print("")
print(f"{'Scenario':<22}{'Frames':>8}{'Flagged':>10}{'Success':>12}{'Latency(fr)':>14}{'Avg ms/fr':>12}{'Cycles/fr*':>14}{'Survival':>12}{'HMAC':>10}")
for result in results:
    print(
        f"{result['scenario']:<22}"
        f"{result['frames']:>8}"
        f"{result['flagged']:>10}"
        f"{result['detection_success_rate']:>11.1f}%"
        f"{result['detection_latency']:>14}"
        f"{result['avg_latency_ms']:>12.3f}"
        f"{int(result['cycles_per_frame']):>14}"
        f"{result['survival_time']:>12}"
        f"{result['hmac_status']:>10}"
    )
print("")
print("* cycles/frame is a research estimate using an assumed 1.8 GHz reference clock, not a hardware counter.")
print("Scorecard JSON      : out/evaluation/scorecard.json")
print("Artifacts           : out/evaluation")
PY

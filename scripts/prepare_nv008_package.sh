#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Copyright (c) 2025 RTVLAS contributors

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NATIVE_DIR="${ROOT_DIR}/native"
EVIDENCE_DIR="${ROOT_DIR}/evidence"
REFERENCE_PDF="${ROOT_DIR}/reference/DAF_26.BZ_R1_PH I.pdf"

mkdir -p "${EVIDENCE_DIR}"

printf '== RTVLAS Reviewer Evidence Refresh ==\n'
printf 'workspace: %s\n' "${ROOT_DIR}"

printf '\n[1/3] Rebuilding native evaluation artifacts...\n'
"${NATIVE_DIR}/scripts/evaluate_all.sh" | tee "${EVIDENCE_DIR}/native_scorecard.txt"

printf '\n[2/3] Rebuilding host benchmark artifacts...\n'
"${NATIVE_DIR}/scripts/benchmark_agent.sh" | tee "${EVIDENCE_DIR}/native_benchmark.txt"

printf '\n[3/3] Syncing committed reviewer evidence...\n'
python3 - "${ROOT_DIR}" "${NATIVE_DIR}" "${EVIDENCE_DIR}" "${REFERENCE_PDF}" <<'PY'
import json
import shutil
import sys
from pathlib import Path

root_dir = Path(sys.argv[1])
native_dir = Path(sys.argv[2])
evidence_dir = Path(sys.argv[3])
reference_pdf = Path(sys.argv[4])
evaluation_dir = native_dir / "out" / "evaluation"
benchmark_dir = native_dir / "out" / "benchmarks"

evidence_dir.mkdir(parents=True, exist_ok=True)

for path in evidence_dir.iterdir():
    if path.name in {"README.md", "native_scorecard.txt", "native_benchmark.txt"}:
        continue
    if path.is_dir():
        shutil.rmtree(path)
    else:
        path.unlink()

artifact_names = [
    "scorecard.json",
    "benchmark_summary.json",
]

for pattern in ("*_proof.bin", "*_trace.json", "*_validator.log", "*_agent_benchmark.log"):
    for source in sorted(evaluation_dir.glob(pattern)):
        shutil.copy2(source, evidence_dir / source.name)
    for source in sorted(benchmark_dir.glob(pattern)):
        shutil.copy2(source, evidence_dir / source.name)

for name in artifact_names:
    source = evaluation_dir / name
    if source.exists():
        shutil.copy2(source, evidence_dir / name)
        continue
    source = benchmark_dir / name
    if source.exists():
        shutil.copy2(source, evidence_dir / name)

scorecard = json.loads((evidence_dir / "scorecard.json").read_text())
benchmark = json.loads((evidence_dir / "benchmark_summary.json").read_text())
for result in benchmark.get("results", []):
    result["log"] = f"evidence/{Path(result['log']).name}"
(evidence_dir / "benchmark_summary.json").write_text(json.dumps(benchmark, indent=2))

for log_path in evidence_dir.glob("*_validator.log"):
    text = log_path.read_text()
    text = text.replace("proof_log=out/evaluation/", "proof_log=evidence/")
    text = text.replace("trace_log=out/evaluation/", "trace_log=evidence/")
    text = text.replace("Scorecard JSON      : out/evaluation/scorecard.json", "Scorecard JSON      : evidence/scorecard.json")
    text = text.replace(str(root_dir), ".")
    log_path.write_text(text)

for text_path in list(evidence_dir.glob("*_agent_benchmark.log")) + [
    evidence_dir / "native_scorecard.txt",
    evidence_dir / "native_benchmark.txt",
]:
    if not text_path.exists():
        continue
    text = text_path.read_text()
    text = text.replace(str(root_dir), ".")
    text_path.write_text(text)

manifest = {
    "topic": {
        "number": "DAF26BZ01-NV008",
        "title": "Runtime Assured Autonomy",
        "component": "DAF / USAF",
        "phase_i_ceiling_usd": 300000,
        "phase_i_duration_months": 6,
    },
    "current_build": {
        "build_timestamp": scorecard["build_timestamp"],
        "git_hash": scorecard["git_hash"],
        "performance_profile": scorecard["performance_profile"],
    },
    "evidence_paths": {
        "scorecard": "evidence/scorecard.json",
        "benchmark_summary": "evidence/benchmark_summary.json",
        "trace_examples": [
            "evidence/spoofed_trace.json",
            "evidence/infeasible_command_trace.json",
            "evidence/corridor_breach_trace.json",
        ],
        "proof_examples": [
            "evidence/spoofed_proof.bin",
            "evidence/infeasible_command_proof.bin",
            "evidence/corridor_breach_proof.bin",
        ],
        "reference_pdf": str(reference_pdf.relative_to(root_dir)) if reference_pdf.exists() else None,
    },
}
(evidence_dir / "manifest.json").write_text(json.dumps(manifest, indent=2))
PY

printf '\nReviewer package refreshed.\n'
printf 'Open first:\n'
printf '  %s\n' "${ROOT_DIR}/README.md"
printf '  %s\n' "${ROOT_DIR}/docs/README.md"
printf '  %s\n' "${ROOT_DIR}/evidence/scorecard.json"

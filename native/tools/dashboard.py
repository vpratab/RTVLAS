#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
#
# Copyright (c) 2025 RTVLAS contributors

from __future__ import annotations

import argparse
import csv
import json
import math
import struct
from dataclasses import dataclass
from pathlib import Path

import matplotlib.animation as animation
import matplotlib.pyplot as plt
import numpy as np
from matplotlib.gridspec import GridSpec
from matplotlib.patches import Rectangle


EARTH_RADIUS_M = 6378137.0
CONSENSUS_WINDOW = 5
PROOF_HEADER_SIZE = 12
PROOF_RECORD_SIZE = 44


@dataclass
class FlightSample:
    timestamp_us: int
    lat_deg: float
    lon_deg: float
    alt_m: float
    roll_rad: float
    pitch_rad: float
    yaw_rad: float
    vx_mps: float
    vy_mps: float
    vz_mps: float


def load_flight_csv(path: Path) -> list[FlightSample]:
    with path.open() as handle:
        reader = csv.DictReader(handle)
        return [
            FlightSample(
                timestamp_us=int(row["timestamp_us"]),
                lat_deg=float(row["lat_deg"]),
                lon_deg=float(row["lon_deg"]),
                alt_m=float(row["alt_m"]),
                roll_rad=float(row["roll_rad"]),
                pitch_rad=float(row["pitch_rad"]),
                yaw_rad=float(row["yaw_rad"]),
                vx_mps=float(row["vx_mps"]),
                vy_mps=float(row["vy_mps"]),
                vz_mps=float(row["vz_mps"]),
            )
            for row in reader
        ]


def gps_to_local(samples: list[FlightSample]) -> np.ndarray:
    lat0 = math.radians(samples[0].lat_deg)
    lon0 = math.radians(samples[0].lon_deg)
    alt0 = samples[0].alt_m
    points = []
    for sample in samples:
        lat = math.radians(sample.lat_deg)
        lon = math.radians(sample.lon_deg)
        north = (lat - lat0) * EARTH_RADIUS_M
        east = (lon - lon0) * EARTH_RADIUS_M * math.cos(lat0)
        down = -(sample.alt_m - alt0)
        points.append((north, east, down))
    return np.asarray(points, dtype=float)


def integrate_imu(samples: list[FlightSample]) -> np.ndarray:
    positions = np.zeros((len(samples), 3), dtype=float)
    for i in range(1, len(samples)):
        dt = (samples[i].timestamp_us - samples[i - 1].timestamp_us) / 1_000_000.0
        positions[i, 0] = positions[i - 1, 0] + samples[i].vx_mps * dt
        positions[i, 1] = positions[i - 1, 1] + samples[i].vy_mps * dt
        positions[i, 2] = positions[i - 1, 2] - samples[i].vz_mps * dt
    return positions


def parse_proof_log(path: Path) -> tuple[bool, list[tuple[int, float]]]:
    data = path.read_bytes()
    if len(data) < PROOF_HEADER_SIZE:
        return False, []
    magic = data[:8]
    version = struct.unpack("<I", data[8:12])[0]
    if magic != b"RTVPROOF" or version != 1 or (len(data) - 12) % PROOF_RECORD_SIZE != 0:
        return False, []

    events: list[tuple[int, float]] = []
    offset = PROOF_HEADER_SIZE
    while offset + PROOF_RECORD_SIZE <= len(data):
        frame_id, residual = struct.unpack("<Qf", data[offset : offset + 12])
        events.append((frame_id, residual))
        offset += PROOF_RECORD_SIZE
    return True, events


def rolling_solver(residuals: np.ndarray) -> dict[str, np.ndarray]:
    threshold = np.zeros_like(residuals)
    trust = np.ones_like(residuals)
    residual_var = np.zeros_like(residuals)
    mean_residual = np.zeros_like(residuals)
    for i in range(len(residuals)):
        start = max(0, i - CONSENSUS_WINDOW + 1)
        window = residuals[start : i + 1]
        mean = float(window.mean())
        var = float(window.var(ddof=1)) if len(window) > 1 else 0.0
        mean_residual[i] = mean
        residual_var[i] = var
        threshold[i] = max(0.75, mean + 2.5 * math.sqrt(var + 1e-6))
        trust[i] = max(0.0, min(1.0, 1.0 - residuals[i] / max(threshold[i], 1e-3)))
    return {
        "residual_peak": residuals,
        "rolling_mean_residual": mean_residual,
        "window_variance": residual_var,
        "dynamic_threshold": threshold,
        "trust_score": trust,
        "decision": np.zeros_like(residuals),
        "health_mask": np.zeros_like(residuals),
        "simulated_severity": np.zeros_like(residuals),
        "recovery_active": np.zeros_like(residuals),
        "recovery_estimate_ned_m": np.zeros((len(residuals), 3), dtype=float),
        "attestation_heartbeat": np.array([""] * len(residuals), dtype=object),
    }


def load_trace_json(path: Path, frame_count: int) -> dict[str, np.ndarray]:
    if not path.exists():
        raise FileNotFoundError(path)
    payload = json.loads(path.read_text())
    result: dict[str, np.ndarray] = {
        "residual_peak": np.zeros(frame_count, dtype=float),
        "rolling_mean_residual": np.zeros(frame_count, dtype=float),
        "window_variance": np.zeros(frame_count, dtype=float),
        "dynamic_threshold": np.zeros(frame_count, dtype=float),
        "trust_score": np.ones(frame_count, dtype=float),
        "decision": np.zeros(frame_count, dtype=float),
        "health_mask": np.zeros(frame_count, dtype=float),
        "simulated_severity": np.zeros(frame_count, dtype=float),
        "recovery_active": np.zeros(frame_count, dtype=float),
        "recovery_estimate_ned_m": np.zeros((frame_count, 3), dtype=float),
        "attestation_heartbeat": np.array([""] * frame_count, dtype=object),
    }
    for record in payload:
        idx = int(record["frame_id"]) - 1
        if idx < 0 or idx >= frame_count:
            continue
        result["residual_peak"][idx] = float(record["residual_peak"])
        result["rolling_mean_residual"][idx] = float(record["rolling_mean_residual"])
        result["window_variance"][idx] = float(record["window_variance"])
        result["dynamic_threshold"][idx] = float(record["dynamic_threshold"])
        result["trust_score"][idx] = float(record["trust_score"])
        result["decision"][idx] = float(record["decision"])
        result["health_mask"][idx] = float(record["health_mask"])
        result["simulated_severity"][idx] = float(record.get("simulated_severity", 0.0))
        result["recovery_active"][idx] = float(record.get("recovery_active", 0.0))
        recovery = record.get("recovery_estimate_ned_m", [0.0, 0.0, 0.0])
        result["recovery_estimate_ned_m"][idx] = np.asarray(recovery, dtype=float)
        result["attestation_heartbeat"][idx] = record["attestation_heartbeat"]
    return result


def health_labels(mask: int) -> str:
    labels = []
    if mask & 1:
        labels.append("GPS")
    if mask & 2:
        labels.append("IMU")
    if mask & 4:
        labels.append("HMAC")
    if mask & 8:
        labels.append("CONSENSUS")
    return ", ".join(labels) if labels else "NONE"


def build_dashboard(
    csv_path: Path,
    proof_path: Path,
    trace_path: Path | None,
    playback_step: int,
) -> None:
    samples = load_flight_csv(csv_path)
    gps_positions = gps_to_local(samples)
    imu_positions = integrate_imu(samples)
    hmac_ok, events = parse_proof_log(proof_path)
    event_frames = {frame_id for frame_id, _ in events}
    timestamps_s = np.asarray([s.timestamp_us / 1_000_000.0 for s in samples], dtype=float)
    residual_distance = np.linalg.norm(gps_positions[:, :2] - imu_positions[:, :2], axis=1)

    trace = load_trace_json(trace_path, len(samples)) if trace_path else rolling_solver(residual_distance)
    trust = trace["trust_score"]
    threshold = trace["dynamic_threshold"]
    mean_residual = trace["rolling_mean_residual"]
    residual_variance = trace["window_variance"]
    decision = trace["decision"]
    health_mask = trace["health_mask"]
    severity = trace["simulated_severity"]
    recovery_active = trace["recovery_active"]
    recovery_path = trace["recovery_estimate_ned_m"]
    heartbeat = trace["attestation_heartbeat"]
    residual_peak = trace["residual_peak"]

    fig = plt.figure(figsize=(16, 9))
    fig.suptitle("RTVLAS Transparent Guardian Playback", fontsize=18, fontweight="bold")
    grid = GridSpec(2, 2, figure=fig, width_ratios=[1.35, 1.0], height_ratios=[1.0, 1.0])

    ax_map = fig.add_subplot(grid[:, 0])
    ax_residual = fig.add_subplot(grid[0, 1])
    ax_status = fig.add_subplot(grid[1, 1])

    ax_map.set_title("Perception vs Reality with Internal Trust Overlay")
    ax_map.set_xlabel("East (m)")
    ax_map.set_ylabel("North (m)")
    ax_map.grid(True, alpha=0.25)
    gps_line, = ax_map.plot(gps_positions[:, 1], gps_positions[:, 0], color="crimson", lw=1.6, alpha=0.35, label="Reported GPS")
    imu_line, = ax_map.plot(imu_positions[:, 1], imu_positions[:, 0], color="royalblue", lw=1.8, alpha=0.90, label="IMU Dead-Reckoning")
    recovery_line, = ax_map.plot(
        [],
        [],
        color="goldenrod",
        lw=2.0,
        alpha=0.95,
        label="Simulated Recovery Path",
    )
    trust_scatter = ax_map.scatter(
        gps_positions[:, 1],
        gps_positions[:, 0],
        c=trust,
        cmap="RdYlGn",
        vmin=0.0,
        vmax=1.0,
        s=26,
        edgecolors="none",
        picker=True,
        label="Internal Trust",
    )
    breach_points = np.array(
        [(gps_positions[frame_id - 1, 1], gps_positions[frame_id - 1, 0]) for frame_id in sorted(event_frames)]
    ) if event_frames else np.empty((0, 2))
    breach_scatter = ax_map.scatter(
        breach_points[:, 0] if len(breach_points) else [],
        breach_points[:, 1] if len(breach_points) else [],
        color="gold",
        edgecolors="black",
        s=42,
        label="Signed Breach",
    )
    current_marker = ax_map.scatter([], [], s=95, color="white", edgecolors="black", zorder=5)
    cbar = fig.colorbar(trust_scatter, ax=ax_map, fraction=0.046, pad=0.04)
    cbar.set_label("Engine Trust Score")
    ax_map.legend(loc="upper left")

    max_extent = max(
        np.abs(gps_positions[:, 1]).max(),
        np.abs(gps_positions[:, 0]).max(),
        np.abs(imu_positions[:, 1]).max(),
        np.abs(imu_positions[:, 0]).max(),
        5.0,
    )
    ax_map.set_xlim(-5, max_extent + 10)
    ax_map.set_ylim(-5, max_extent + 10)

    annotation = ax_map.annotate(
        "",
        xy=(0, 0),
        xytext=(18, 18),
        textcoords="offset points",
        bbox=dict(boxstyle="round", fc="white", ec="black", alpha=0.95),
        arrowprops=dict(arrowstyle="->"),
    )
    annotation.set_visible(False)

    ax_residual.set_title("Residual Magnitude and Solver Threshold")
    ax_residual.set_xlabel("Time (s)")
    ax_residual.set_ylabel("Residual / Threshold")
    ax_residual.grid(True, alpha=0.25)
    residual_line, = ax_residual.plot([], [], color="black", lw=1.8, label="Residual Peak")
    mean_line, = ax_residual.plot([], [], color="steelblue", lw=1.5, label="Rolling Mean")
    threshold_line, = ax_residual.plot([], [], color="orange", lw=1.8, ls="--", label="Dynamic Threshold")
    ax_residual.legend(loc="upper left")
    ax_residual.set_xlim(timestamps_s[0], timestamps_s[-1])
    ax_residual.set_ylim(0, max(float(residual_peak.max()), float(threshold.max()), 1.0) * 1.15 + 0.25)

    ax_status.set_title("Trust, Health, and Attestation")
    ax_status.set_xlim(0, 1)
    ax_status.set_ylim(0, 1)
    ax_status.axis("off")
    trust_bar_bg = Rectangle((0.08, 0.64), 0.84, 0.12, facecolor="#1e293b", edgecolor="none")
    trust_bar = Rectangle((0.08, 0.64), 0.0, 0.12, facecolor="#22c55e", edgecolor="none")
    hmac_box = Rectangle((0.08, 0.20), 0.34, 0.20, facecolor="#16a34a" if hmac_ok else "#dc2626")
    ax_status.add_patch(trust_bar_bg)
    ax_status.add_patch(trust_bar)
    ax_status.add_patch(hmac_box)
    trust_text = ax_status.text(0.08, 0.81, "Trust Score: 100.0%", fontsize=14, fontweight="bold")
    hmac_text = ax_status.text(0.11, 0.29, "HMAC FORMAT OK" if hmac_ok else "HMAC INVALID", fontsize=12, color="white", fontweight="bold")
    event_text = ax_status.text(0.48, 0.34, "Signed events: 0", fontsize=12, fontweight="bold")
    variance_text = ax_status.text(0.48, 0.23, "Window variance: 0.0000", fontsize=12)
    reason_text = ax_status.text(0.08, 0.49, "Frame: 1", fontsize=11)

    def update_annotation(index: int) -> None:
        annotation.xy = (gps_positions[index, 1], gps_positions[index, 0])
        annotation.set_text(
            "\n".join(
                [
                    f"Frame {index + 1}",
                    f"Decision: {int(decision[index])}",
                    f"Trust: {trust[index] * 100.0:0.1f}%",
                    f"Mean Residual: {mean_residual[index]:0.3f}",
                    f"Variance: {residual_variance[index]:0.4f}",
                    f"Threshold: {threshold[index]:0.3f}",
                    f"Severity: {int(severity[index])}",
                    f"Health: {health_labels(int(health_mask[index]))}",
                    f"HMAC: {str(heartbeat[index])[:16]}...",
                ]
            )
        )
        annotation.set_visible(True)

    def on_pick(event) -> None:
        if event.artist is not trust_scatter or len(event.ind) == 0:
            return
        index = int(event.ind[0])
        update_annotation(index)
        fig.canvas.draw_idle()

    fig.canvas.mpl_connect("pick_event", on_pick)

    def update(frame_idx: int):
        idx = min(frame_idx * playback_step, len(samples) - 1)
        residual_line.set_data(timestamps_s[: idx + 1], residual_peak[: idx + 1])
        mean_line.set_data(timestamps_s[: idx + 1], mean_residual[: idx + 1])
        threshold_line.set_data(timestamps_s[: idx + 1], threshold[: idx + 1])
        current_marker.set_offsets(np.array([[gps_positions[idx, 1], gps_positions[idx, 0]]]))
        active_indices = np.where(recovery_active[: idx + 1] > 0.5)[0]
        if active_indices.size:
            recovery_line.set_data(recovery_path[active_indices, 1], recovery_path[active_indices, 0])
        else:
            recovery_line.set_data([], [])

        current_trust = trust[idx]
        trust_bar.set_width(0.84 * current_trust)
        trust_bar.set_facecolor("#22c55e" if current_trust > 0.65 else "#f59e0b" if current_trust > 0.35 else "#dc2626")
        trust_text.set_text(f"Trust Score: {current_trust * 100.0:0.1f}%")
        signed_events_so_far = sum(1 for frame_id, _ in events if frame_id <= idx + 1)
        event_text.set_text(f"Signed events: {signed_events_so_far}")
        variance_text.set_text(
            f"Window variance: {residual_variance[idx]:0.4f}\nDynamic threshold: {threshold[idx]:0.4f}\nSeverity: {int(severity[idx])}"
        )
        hmac_box.set_facecolor("#dc2626" if signed_events_so_far > 0 else ("#16a34a" if hmac_ok else "#dc2626"))
        hmac_text.set_text("BREACH LOG ACTIVE" if signed_events_so_far > 0 else ("HMAC FORMAT OK" if hmac_ok else "HMAC INVALID"))
        reason_text.set_text(
            f"Frame: {idx + 1}\nHealth: {health_labels(int(health_mask[idx]))}\nDecision: {int(decision[idx])}\nRecovery: {'ON' if recovery_active[idx] > 0.5 else 'OFF'}"
        )
        return residual_line, mean_line, threshold_line, recovery_line, current_marker, trust_bar, trust_text, hmac_text, event_text, variance_text, reason_text

    frame_count = math.ceil(len(samples) / playback_step)
    animation.FuncAnimation(
        fig,
        update,
        frames=frame_count,
        interval=35,
        blit=False,
        repeat=False,
    )
    plt.tight_layout()
    plt.show()


def main() -> None:
    parser = argparse.ArgumentParser(description="RTVLAS forensic playback dashboard")
    parser.add_argument("flight_csv", type=Path)
    parser.add_argument("proof_log", type=Path)
    parser.add_argument("trace_json", type=Path, nargs="?", default=None)
    parser.add_argument("--step", type=int, default=2, help="samples advanced per animation frame")
    args = parser.parse_args()
    build_dashboard(args.flight_csv, args.proof_log, args.trace_json, max(1, args.step))


if __name__ == "__main__":
    main()

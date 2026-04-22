#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
#
# Copyright (c) 2025 RTVLAS contributors

from __future__ import annotations

import csv
import math
from pathlib import Path


ROOT = Path(__file__).resolve().parent
NOMINAL = ROOT / "nominal_flight.csv"
SPOOFED = ROOT / "spoofed_flight.csv"
INTERMITTENT = ROOT / "intermittent_spoof.csv"
JAMMED_SPOOFED = ROOT / "jammed_then_spoofed.csv"
STEALTH_DRIFT = ROOT / "stealth_drift.csv"
TIME_SHIFT = ROOT / "time_shift.csv"
INFEASIBLE_COMMAND = ROOT / "infeasible_command.csv"
CORRIDOR_BREACH = ROOT / "corridor_breach.csv"

LAT0 = 30.2672
LON0 = -97.7431
ALT0 = 120.0
DT = 0.1
FRAMES = 240
R_EARTH = 6378137.0


def meters_to_lat(meters: float) -> float:
    return (meters / R_EARTH) * 180.0 / math.pi


def meters_to_lon(meters: float, lat_deg: float) -> float:
    return (meters / (R_EARTH * math.cos(math.radians(lat_deg)))) * 180.0 / math.pi


def build_rows(mode: str) -> list[list[float]]:
    rows: list[list[float]] = []
    north = 0.0
    east = 0.0
    yaw = 0.12
    stealth_offset_east = 0.0
    time_shift_us = 0

    for i in range(FRAMES):
        timestamp_us = int((i + 1) * DT * 1_000_000)
        vx = 11.8 + 0.45 * math.sin(i * 0.07)
        vy = 0.6 + 0.18 * math.cos(i * 0.05)
        vz = 0.02 * math.sin(i * 0.03)
        heading = math.atan2(vy, vx)
        north += vx * DT
        east += vy * DT

        gps_north = north
        gps_east = east
        command_mask = 0b1111
        commanded_vx = vx
        commanded_vy = vy
        commanded_vz = vz
        commanded_heading = heading
        commanded_climb = vz
        corridor_error = 0.55 + 0.12 * math.sin(i * 0.09)
        corridor_half_width = 4.0

        if mode == "spoofed" and i >= 120:
            drift = (i - 119) * 1.8
            gps_east += drift
            if i >= 170:
                gps_north += 18.0
                gps_east += 30.0
        elif mode == "jammed_then_spoofed":
            if 90 <= i < 120:
                lat = 0.0
                lon = 0.0
                roll = 0.015 * math.sin(i * 0.05)
                pitch = 0.01 * math.cos(i * 0.04)
                yaw += 0.0008 + 0.0003 * math.sin(i * 0.06)
                rows.append(
                    [
                        timestamp_us,
                        lat,
                        lon,
                        0.0,
                        roll,
                        pitch,
                        yaw,
                        vx,
                        vy,
                        vz,
                        command_mask,
                        commanded_vx,
                        commanded_vy,
                        commanded_vz,
                        commanded_heading,
                        commanded_climb,
                        corridor_error,
                        corridor_half_width,
                    ]
                )
                continue
            if i >= 120:
                drift = (i - 119) * 1.4
                gps_north += 12.0 + 0.25 * drift
                gps_east += 22.0 + drift
        elif mode == "intermittent":
            active_burst = (
                70 <= i < 88
                or 110 <= i < 124
                or 168 <= i < 190
            )
            if active_burst:
                burst_drift = 1.2 * (1 + (i % 9))
                gps_east += burst_drift
                if 176 <= i < 184:
                    gps_north += 10.0
        elif mode == "stealth_drift" and i >= 120:
            drift_rate = 0.001 * math.pow(1.18, i - 120)
            stealth_offset_east += drift_rate * DT
            gps_east += stealth_offset_east
        elif mode == "time_shift" and i >= 140:
            time_shift_us += 1400 + int(85 * (i - 139))
            timestamp_us += time_shift_us
        elif mode == "infeasible_command" and i >= 120:
            commanded_speed = 58.0 + 1.5 * math.sin(i * 0.15)
            heading_offset = 1.2 if ((i - 120) // 4) % 2 == 0 else -1.2
            commanded_heading = heading + heading_offset
            commanded_vx = commanded_speed * math.cos(commanded_heading)
            commanded_vy = commanded_speed * math.sin(commanded_heading)
            commanded_vz = 10.0 if ((i - 120) // 6) % 2 == 0 else -10.0
            commanded_climb = commanded_vz
            corridor_error = 0.9
        elif mode == "corridor_breach" and i >= 140:
            corridor_error = min(12.0, 4.0 + 0.22 * (i - 139))

        lat = LAT0 + meters_to_lat(gps_north)
        lon = LON0 + meters_to_lon(gps_east, LAT0)
        roll = 0.015 * math.sin(i * 0.05)
        pitch = 0.01 * math.cos(i * 0.04)
        yaw += 0.0008 + 0.0003 * math.sin(i * 0.06)
        rows.append(
            [
                timestamp_us,
                lat,
                lon,
                ALT0,
                roll,
                pitch,
                yaw,
                vx,
                vy,
                vz,
                command_mask,
                commanded_vx,
                commanded_vy,
                commanded_vz,
                commanded_heading,
                commanded_climb,
                corridor_error,
                corridor_half_width,
            ]
        )
    return rows


def write_dataset(path: Path, rows: list[list[float]]) -> None:
    with path.open("w", newline="") as handle:
        writer = csv.writer(handle)
        writer.writerow(
            [
                "timestamp_us",
                "lat_deg",
                "lon_deg",
                "alt_m",
                "roll_rad",
                "pitch_rad",
                "yaw_rad",
                "vx_mps",
                "vy_mps",
                "vz_mps",
                "command_validity_mask",
                "commanded_vx_mps",
                "commanded_vy_mps",
                "commanded_vz_mps",
                "commanded_heading_rad",
                "commanded_climb_rate_mps",
                "corridor_error_m",
                "corridor_half_width_m",
            ]
        )
        writer.writerows(rows)


def main() -> None:
    ROOT.mkdir(parents=True, exist_ok=True)
    write_dataset(NOMINAL, build_rows(mode="nominal"))
    write_dataset(SPOOFED, build_rows(mode="spoofed"))
    write_dataset(INTERMITTENT, build_rows(mode="intermittent"))
    write_dataset(JAMMED_SPOOFED, build_rows(mode="jammed_then_spoofed"))
    write_dataset(STEALTH_DRIFT, build_rows(mode="stealth_drift"))
    write_dataset(TIME_SHIFT, build_rows(mode="time_shift"))
    write_dataset(INFEASIBLE_COMMAND, build_rows(mode="infeasible_command"))
    write_dataset(CORRIDOR_BREACH, build_rows(mode="corridor_breach"))
    print(f"wrote {NOMINAL}")
    print(f"wrote {SPOOFED}")
    print(f"wrote {INTERMITTENT}")
    print(f"wrote {JAMMED_SPOOFED}")
    print(f"wrote {STEALTH_DRIFT}")
    print(f"wrote {TIME_SHIFT}")
    print(f"wrote {INFEASIBLE_COMMAND}")
    print(f"wrote {CORRIDOR_BREACH}")


if __name__ == "__main__":
    main()

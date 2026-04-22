#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
#
# Copyright (c) 2025 RTVLAS contributors

from __future__ import annotations

import argparse
import csv
import socket
import time
from pathlib import Path


MAVLINK_V2_STX = 0xFD
MAVLINK_MSG_ID_ATTITUDE = 30
MAVLINK_MSG_ID_GLOBAL_POSITION_INT = 33
MAVLINK_CRC_EXTRA_ATTITUDE = 39
MAVLINK_CRC_EXTRA_GLOBAL_POSITION_INT = 104


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Replay direct RTVLAS flight CSVs as MAVLink v2 UDP traffic."
    )
    parser.add_argument("--input", required=True, help="Path to direct flight CSV")
    parser.add_argument("--dest", default="127.0.0.1:14550", help="UDP destination host:port")
    parser.add_argument(
        "--rate",
        type=float,
        default=1.0,
        help="Playback rate multiplier; 1.0 follows timestamps, 0 disables sleeping",
    )
    parser.add_argument(
        "--max-frames",
        type=int,
        default=0,
        help="Optional frame limit for smoke tests",
    )
    return parser.parse_args()


def mavlink_crc_accumulate(crc: int, byte: int) -> int:
    tmp = byte ^ (crc & 0xFF)
    tmp ^= (tmp << 4) & 0xFF
    return ((crc >> 8) ^ (tmp << 8) ^ (tmp << 3) ^ (tmp >> 4)) & 0xFFFF


def mavlink_checksum(frame_without_magic: bytes, crc_extra: int) -> int:
    crc = 0xFFFF
    for byte in frame_without_magic:
        crc = mavlink_crc_accumulate(crc, byte)
    return mavlink_crc_accumulate(crc, crc_extra)


def mavlink_v2_frame(seq: int, msg_id: int, payload: bytes, crc_extra: int) -> bytes:
    header = bytes(
        [
            len(payload),
            0,
            0,
            seq & 0xFF,
            1,
            1,
            msg_id & 0xFF,
            (msg_id >> 8) & 0xFF,
            (msg_id >> 16) & 0xFF,
        ]
    )
    checksum = mavlink_checksum(header + payload, crc_extra)
    return bytes([MAVLINK_V2_STX]) + header + payload + checksum.to_bytes(2, "little")


def load_rows(path: Path) -> list[dict[str, float]]:
    rows: list[dict[str, float]] = []
    with path.open() as handle:
        reader = csv.DictReader(handle)
        for row in reader:
            rows.append(
                {
                    "timestamp_us": int(row["timestamp_us"]),
                    "lat_deg": float(row["lat_deg"]),
                    "lon_deg": float(row["lon_deg"]),
                    "alt_m": float(row["alt_m"]),
                    "roll_rad": float(row["roll_rad"]),
                    "pitch_rad": float(row["pitch_rad"]),
                    "yaw_rad": float(row["yaw_rad"]),
                    "vx_mps": float(row["vx_mps"]),
                    "vy_mps": float(row["vy_mps"]),
                    "vz_mps": float(row["vz_mps"]),
                }
            )
    return rows


def f32_bytes(value: float) -> bytes:
    import struct

    return struct.pack("<f", float(value))


def i32_bytes(value: int) -> bytes:
    return int(value).to_bytes(4, "little", signed=True)


def i16_bytes(value: int) -> bytes:
    return int(value).to_bytes(2, "little", signed=True)


def build_attitude_payload(row: dict[str, float], previous: dict[str, float] | None) -> bytes:
    if previous is None:
        rollspeed = pitchspeed = yawspeed = 0.0
    else:
        dt = max(1.0e-6, (row["timestamp_us"] - previous["timestamp_us"]) / 1_000_000.0)
        rollspeed = (row["roll_rad"] - previous["roll_rad"]) / dt
        pitchspeed = (row["pitch_rad"] - previous["pitch_rad"]) / dt
        yawspeed = (row["yaw_rad"] - previous["yaw_rad"]) / dt

    payload = bytearray()
    payload.extend(int(row["timestamp_us"] / 1000).to_bytes(4, "little"))
    payload.extend(f32_bytes(row["roll_rad"]))
    payload.extend(f32_bytes(row["pitch_rad"]))
    payload.extend(f32_bytes(row["yaw_rad"]))
    payload.extend(f32_bytes(rollspeed))
    payload.extend(f32_bytes(pitchspeed))
    payload.extend(f32_bytes(yawspeed))
    return bytes(payload)


def build_global_position_payload(row: dict[str, float]) -> bytes:
    lat_e7 = int(round(row["lat_deg"] * 1.0e7))
    lon_e7 = int(round(row["lon_deg"] * 1.0e7))
    alt_mm = int(round(row["alt_m"] * 1000.0))
    vx_cms = int(round(row["vx_mps"] * 100.0))
    vy_cms = int(round(row["vy_mps"] * 100.0))
    vz_cms = int(round(row["vz_mps"] * 100.0))

    payload = bytearray()
    payload.extend(int(row["timestamp_us"] / 1000).to_bytes(4, "little"))
    payload.extend(i32_bytes(lat_e7))
    payload.extend(i32_bytes(lon_e7))
    payload.extend(i32_bytes(alt_mm))
    payload.extend(i32_bytes(alt_mm))
    payload.extend(i16_bytes(vx_cms))
    payload.extend(i16_bytes(vy_cms))
    payload.extend(i16_bytes(vz_cms))
    payload.extend((0).to_bytes(2, "little"))
    return bytes(payload)


def main() -> None:
    args = parse_args()
    rows = load_rows(Path(args.input))
    if not rows:
        raise SystemExit("no rows loaded from input CSV")

    host, port_text = args.dest.rsplit(":", 1)
    destination = (host, int(port_text))
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    print(f"udp_dest={host}:{port_text}")

    sequence = 0
    previous = None
    limit = args.max_frames if args.max_frames > 0 else len(rows)
    for index, row in enumerate(rows[:limit]):
        attitude = build_attitude_payload(row, previous)
        gps = build_global_position_payload(row)
        packet = (
            mavlink_v2_frame(sequence, MAVLINK_MSG_ID_ATTITUDE, attitude, MAVLINK_CRC_EXTRA_ATTITUDE)
            + mavlink_v2_frame(
                (sequence + 1) & 0xFF,
                MAVLINK_MSG_ID_GLOBAL_POSITION_INT,
                gps,
                MAVLINK_CRC_EXTRA_GLOBAL_POSITION_INT,
            )
        )
        sock.sendto(packet, destination)
        previous = row
        sequence = (sequence + 2) & 0xFF

        if args.rate > 0 and index + 1 < limit:
            delta_us = rows[index + 1]["timestamp_us"] - row["timestamp_us"]
            time.sleep(max(0.0, delta_us / 1_000_000.0 / args.rate))

    print(f"frames_sent={min(limit, len(rows))}")


if __name__ == "__main__":
    main()

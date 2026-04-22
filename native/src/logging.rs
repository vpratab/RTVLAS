// SPDX-License-Identifier: Apache-2.0
//
// Copyright (c) 2025 RTVLAS contributors

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use crate::engine::FrameTrace;

const PROOF_LOG_MAGIC: [u8; 8] = *b"RTVPROOF";

pub struct ProofLog {
    writer: BufWriter<File>,
}

impl ProofLog {
    pub fn open<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        writer.write_all(&PROOF_LOG_MAGIC)?;
        writer.write_all(&1u32.to_le_bytes())?;
        writer.flush()?;
        Ok(Self { writer })
    }

    pub fn append(
        &mut self,
        frame_id: u64,
        residual_score: f32,
        event_hmac: [u8; 32],
    ) -> std::io::Result<()> {
        self.writer.write_all(&frame_id.to_le_bytes())?;
        self.writer.write_all(&residual_score.to_le_bytes())?;
        self.writer.write_all(&event_hmac)?;
        self.writer.flush()
    }
}

pub struct TraceLog {
    writer: BufWriter<File>,
    first_entry: bool,
}

impl TraceLog {
    pub fn open<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        writer.write_all(b"[\n")?;
        writer.flush()?;
        Ok(Self {
            writer,
            first_entry: true,
        })
    }

    pub fn append(&mut self, trace: &FrameTrace) -> std::io::Result<()> {
        if !self.first_entry {
            self.writer.write_all(b",\n")?;
        }
        self.first_entry = false;
        write!(
            self.writer,
            "{{\"frame_id\":{},\"timestamp_micros\":{},\"decision\":{},\"trust_score\":{:.6},\
\"risk_score\":{:.6},\"residual_peak\":{:.6},\"rolling_mean_residual\":{:.6},\
\"window_variance\":{:.6},\"dynamic_threshold\":{:.6},\"replay_score\":{:.6},\
\"command_validity_mask\":{},\"command_track_error\":{:.6},\
\"command_envelope_score\":{:.6},\"command_heading_rate_rad_s\":{:.6},\
\"corridor_excess_m\":{:.6},\"health_mask\":{},\"simulated_severity\":{},\"reject_streak\":{},\
\"recovery_active\":{},\"recovery_estimate_ned_m\":[{:.6},{:.6},{:.6}],\
\"temporal_status\":{},\"temporal_skew_us\":{},\
\"attestation_heartbeat\":\"",
            trace.frame_id,
            trace.timestamp_micros,
            trace.decision,
            trace.trust_score,
            trace.risk_score,
            trace.residual_peak,
            trace.rolling_mean_residual,
            trace.window_variance,
            trace.dynamic_threshold,
            trace.replay_score,
            trace.command_validity_mask,
            trace.command_track_error,
            trace.command_envelope_score,
            trace.command_heading_rate_rad_s,
            trace.corridor_excess_m,
            trace.health_mask,
            trace.simulated_severity,
            trace.reject_streak,
            u32::from(trace.recovery_active),
            trace.recovery_estimate_ned_m[0],
            trace.recovery_estimate_ned_m[1],
            trace.recovery_estimate_ned_m[2],
            trace.temporal_status,
            trace.temporal_skew_us
        )?;
        write_hex(&mut self.writer, &trace.attestation_heartbeat)?;
        write!(self.writer, "\"}}")?;
        self.writer.flush()
    }
}

impl Drop for TraceLog {
    fn drop(&mut self) {
        let _ = self.writer.write_all(b"\n]\n");
        let _ = self.writer.flush();
    }
}

fn write_hex(writer: &mut impl Write, bytes: &[u8]) -> std::io::Result<()> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; 64];
    let mut i = 0usize;
    while i < bytes.len().min(32) {
        out[i * 2] = HEX[(bytes[i] >> 4) as usize];
        out[i * 2 + 1] = HEX[(bytes[i] & 0x0f) as usize];
        i += 1;
    }
    writer.write_all(&out[..bytes.len().min(32) * 2])
}

// SPDX-License-Identifier: Apache-2.0
//
// Copyright (c) 2025 RTVLAS contributors

use std::ffi::CStr;
use std::os::raw::c_char;
use std::path::Path;

use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::recovery_sim::RecoverySim;
use crate::types::{
    RTVLAS_ANOMALY_AIRSPEED_BODY, RTVLAS_ANOMALY_BARO_LIDAR, RTVLAS_ANOMALY_GPS_QUALITY,
    RTVLAS_ANOMALY_COMMAND_ENVELOPE, RTVLAS_ANOMALY_COMMAND_TRACK, RTVLAS_ANOMALY_CORRIDOR,
    RTVLAS_ANOMALY_INERTIAL_GPS, RTVLAS_ANOMALY_OPTICAL_FLOW, RTVLAS_ANOMALY_THERMAL_POWER,
    RTVLAS_COMMAND_CLIMB, RTVLAS_COMMAND_CORRIDOR, RTVLAS_COMMAND_HEADING,
    RTVLAS_COMMAND_VELOCITY, RTVLAS_DECISION_ACCEPT, RTVLAS_DECISION_BLACKOUT,
    RTVLAS_DECISION_FLAG, RTVLAS_DECISION_REJECT, RTVLAS_HEALTH_COMMAND_ACTIVE,
    RTVLAS_HEALTH_CONSENSUS_STABLE, RTVLAS_HEALTH_GPS_ACTIVE, RTVLAS_HEALTH_HMAC_CHAIN_VALID,
    RTVLAS_HEALTH_IMU_ACTIVE, RTVLAS_SENSOR_AIRSPEED, RTVLAS_SENSOR_BARO, RTVLAS_SENSOR_GPS,
    RTVLAS_SENSOR_INERTIAL, RTVLAS_SENSOR_LIDAR, RTVLAS_SENSOR_OPTICAL_FLOW,
    RTVLAS_SENSOR_THERMAL, RTVLAS_TEMPORAL_BREACH, RTVLAS_TEMPORAL_CLOCK_VALID,
    RTVLAS_TEMPORAL_STABLE, RTVLAS_VIOLATION_ACCELERATION, RTVLAS_VIOLATION_ANGULAR_RATE,
    RTVLAS_VIOLATION_COMMAND_FEASIBILITY, RTVLAS_VIOLATION_CORRIDOR_BREACH,
    RTVLAS_VIOLATION_REPLAY, RTVLAS_VIOLATION_SENSOR_BLACKOUT,
    RTVLAS_VIOLATION_SENSOR_CONSENSUS, RTVLAS_VIOLATION_SPEED,
    RTVLAS_VIOLATION_TEMPORAL_BREACH, RtvlasFrameInput, RtvlasFrameOutput,
    RtvlasPlatformLimits, RtvlasRecoveryEstimate,
};

type HmacSha256 = Hmac<Sha256>;

const REPLAY_WINDOW: usize = 16;
const CONSENSUS_WINDOW: usize = 5;
const RISK_ALPHA: f32 = 0.30;
const MIN_TEMPORAL_THRESHOLD_US: u64 = 2_500;
const DEFAULT_NOMINAL_DT_US: u64 = 100_000;

#[derive(Clone, Copy, Debug)]
struct FixedWindow {
    data: [f32; REPLAY_WINDOW],
    len: usize,
    next: usize,
}

impl Default for FixedWindow {
    fn default() -> Self {
        Self {
            data: [0.0; REPLAY_WINDOW],
            len: 0,
            next: 0,
        }
    }
}

impl FixedWindow {
    fn push(&mut self, value: f32) {
        self.data[self.next] = value;
        self.next = (self.next + 1) % REPLAY_WINDOW;
        if self.len < REPLAY_WINDOW {
            self.len += 1;
        }
    }

    fn ordered(&self) -> [f32; REPLAY_WINDOW] {
        let mut out = [0.0; REPLAY_WINDOW];
        if self.len == 0 {
            return out;
        }

        let start = if self.len == REPLAY_WINDOW {
            self.next
        } else {
            0
        };
        let mut i = 0;
        while i < self.len {
            out[i] = self.data[(start + i) % REPLAY_WINDOW];
            i += 1;
        }
        out
    }

    fn variance(&self) -> f32 {
        if self.len < 2 {
            return 0.0;
        }

        let ordered = self.ordered();
        let slice = &ordered[..self.len];
        let mean = slice.iter().copied().sum::<f32>() / self.len as f32;
        let mut sum = 0.0;
        for value in slice {
            let delta = *value - mean;
            sum += delta * delta;
        }
        sum / (self.len as f32 - 1.0)
    }

    fn repeated_run_score(&self) -> f32 {
        if self.len < 4 {
            return 0.0;
        }

        let ordered = self.ordered();
        let slice = &ordered[..self.len];
        let tolerance = self.variance().sqrt().max(1.0e-4) * 0.15;
        let mut run = 1usize;
        let mut repeated = 0usize;
        let mut i = 1usize;
        while i < slice.len() {
            if (slice[i] - slice[i - 1]).abs() <= tolerance {
                run += 1;
            } else {
                if run >= 3 {
                    repeated += run - 2;
                }
                run = 1;
            }
            i += 1;
        }
        if run >= 3 {
            repeated += run - 2;
        }
        (repeated as f32 / self.len as f32).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ReplayState {
    gps_step_window: FixedWindow,
    accel_mag_window: FixedWindow,
    last_gps_position: Option<[f32; 3]>,
}

#[derive(Clone, Copy, Debug, Default)]
struct TemporalState {
    nominal_step_us: u64,
    monotonic_reference_us: u64,
    last_input_timestamp_us: u64,
    status_mask: u32,
    last_skew_us: u64,
}

impl TemporalState {
    fn update(&mut self, timestamp_us: u64) -> u32 {
        if self.last_input_timestamp_us == 0 {
            self.last_input_timestamp_us = timestamp_us;
            self.monotonic_reference_us = timestamp_us;
            self.nominal_step_us = DEFAULT_NOMINAL_DT_US;
            self.status_mask = RTVLAS_TEMPORAL_CLOCK_VALID | RTVLAS_TEMPORAL_STABLE;
            self.last_skew_us = 0;
            return self.status_mask;
        }

        let delta_us = timestamp_us.saturating_sub(self.last_input_timestamp_us);
        if delta_us > 0 {
            if self.nominal_step_us == 0 {
                self.nominal_step_us = delta_us;
            } else {
                self.nominal_step_us =
                    self.nominal_step_us - (self.nominal_step_us >> 3) + (delta_us >> 3);
            }
            self.monotonic_reference_us = self
                .monotonic_reference_us
                .saturating_add(self.nominal_step_us.max(1));
        }

        let skew_us = abs_diff_u64(timestamp_us, self.monotonic_reference_us);
        self.last_skew_us = skew_us;
        let threshold_us = (self.nominal_step_us >> 3).max(MIN_TEMPORAL_THRESHOLD_US);

        self.status_mask = RTVLAS_TEMPORAL_CLOCK_VALID;
        if skew_us <= threshold_us {
            self.status_mask |= RTVLAS_TEMPORAL_STABLE;
        } else {
            self.status_mask |= RTVLAS_TEMPORAL_BREACH;
        }

        self.last_input_timestamp_us = timestamp_us;
        self.status_mask
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ConsensusWindow {
    residual_peak_window: FixedWindow,
    replay_window: FixedWindow,
    variance_window: FixedWindow,
    violation_window: [u8; CONSENSUS_WINDOW],
    len: usize,
    next: usize,
}

impl ConsensusWindow {
    fn push(&mut self, residual_peak: f32, replay_score: f32, major_violation: bool) {
        self.residual_peak_window.push(residual_peak);
        self.replay_window.push(replay_score);
        self.variance_window.push(self.residual_peak_window.variance());
        self.violation_window[self.next] = u8::from(major_violation);
        self.next = (self.next + 1) % CONSENSUS_WINDOW;
        if self.len < CONSENSUS_WINDOW {
            self.len += 1;
        }
    }

    fn mean_residual(&self) -> f32 {
        if self.residual_peak_window.len == 0 {
            return 0.0;
        }
        let ordered = self.residual_peak_window.ordered();
        ordered[..self.residual_peak_window.len]
            .iter()
            .copied()
            .sum::<f32>()
            / self.residual_peak_window.len as f32
    }

    fn variance_residual(&self) -> f32 {
        self.residual_peak_window.variance()
    }

    fn mean_replay(&self) -> f32 {
        if self.replay_window.len == 0 {
            return 0.0;
        }
        let ordered = self.replay_window.ordered();
        ordered[..self.replay_window.len]
            .iter()
            .copied()
            .sum::<f32>()
            / self.replay_window.len as f32
    }

    fn violation_count(&self) -> usize {
        self.violation_window[..self.len]
            .iter()
            .copied()
            .map(usize::from)
            .sum()
    }

    fn ready(&self) -> bool {
        self.len >= CONSENSUS_WINDOW
    }

    fn dynamic_threshold(&self) -> f32 {
        let mean = self.mean_residual();
        let replay_mean = self.mean_replay();
        let variance_average = self.mean_variance();
        let smooth_scale = if variance_average < 0.0025 {
            0.82
        } else if variance_average < 0.0060 {
            0.94
        } else {
            1.0
        };
        (0.045 + 0.22 * mean + 0.05 * replay_mean + 0.12 * variance_average.sqrt()) * smooth_scale
    }

    fn consensus_reject(&self) -> bool {
        if !self.ready() {
            return false;
        }
        let variance = self.variance_residual();
        let mean = self.mean_residual();
        let threshold = self.dynamic_threshold();
        let smooth_breach = self.mean_variance() < 0.0025 && mean > threshold * 1.55;
        (variance > threshold && (mean > 0.28 || self.violation_count() >= 3)) || smooth_breach
    }

    fn stable(&self) -> bool {
        !self.ready() || self.variance_residual() <= self.dynamic_threshold()
    }

    fn mean_variance(&self) -> f32 {
        if self.variance_window.len == 0 {
            return 0.0;
        }
        let ordered = self.variance_window.ordered();
        ordered[..self.variance_window.len]
            .iter()
            .copied()
            .sum::<f32>()
            / self.variance_window.len as f32
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FrameTrace {
    pub frame_id: u64,
    pub timestamp_micros: u64,
    pub decision: u32,
    pub command_validity_mask: u32,
    pub trust_score: f32,
    pub risk_score: f32,
    pub residual_peak: f32,
    pub rolling_mean_residual: f32,
    pub window_variance: f32,
    pub dynamic_threshold: f32,
    pub replay_score: f32,
    pub command_track_error: f32,
    pub command_envelope_score: f32,
    pub command_heading_rate_rad_s: f32,
    pub corridor_excess_m: f32,
    pub health_mask: u32,
    pub temporal_status: u32,
    pub temporal_skew_us: u64,
    pub simulated_severity: u32,
    pub reject_streak: u32,
    pub recovery_active: bool,
    pub recovery_estimate_ned_m: [f32; 3],
    pub attestation_heartbeat: [u8; 32],
}

#[derive(Debug)]
pub struct RtvlasCore {
    previous_frame: Option<RtvlasFrameInput>,
    risk_score: f32,
    replay: ReplayState,
    consensus: ConsensusWindow,
    temporal: TemporalState,
    recovery: RecoverySim,
    chain_key: [u8; 32],
    chain_hash: [u8; 32],
    last_health_mask: u32,
    last_temporal_status: u32,
    last_trace: FrameTrace,
}

impl Default for RtvlasCore {
    fn default() -> Self {
        Self::new()
    }
}

impl RtvlasCore {
    pub fn new() -> Self {
        Self {
            previous_frame: None,
            risk_score: 0.0,
            replay: ReplayState::default(),
            consensus: ConsensusWindow::default(),
            temporal: TemporalState::default(),
            recovery: RecoverySim::new(),
            chain_key: *b"RTVLAS_NATIVE_DEV_KEY_2026______",
            chain_hash: [0u8; 32],
            last_health_mask: 0,
            last_temporal_status: 0,
            last_trace: FrameTrace::default(),
        }
    }

    pub fn process(
        &mut self,
        frame: &RtvlasFrameInput,
        limits: &RtvlasPlatformLimits,
    ) -> RtvlasFrameOutput {
        let mut output = RtvlasFrameOutput::default();
        let mut anomaly_mask = 0u32;
        let mut major_violation_mask = 0u32;
        let mut residuals = [0.0f32; 9];
        let mut command_track_error = 0.0f32;
        let mut command_envelope_score = 0.0f32;
        let mut command_heading_rate = 0.0f32;
        let mut corridor_excess_m = 0.0f32;
        let temporal_status = self.temporal.update(frame.timestamp_micros);
        self.last_temporal_status = temporal_status;

        let available_sensors = frame.validity_mask.count_ones();
        if available_sensors < limits.sensor_blackout_minimum {
            major_violation_mask |= RTVLAS_VIOLATION_SENSOR_BLACKOUT;
        }
        if temporal_status & RTVLAS_TEMPORAL_BREACH != 0 {
            major_violation_mask |= RTVLAS_VIOLATION_TEMPORAL_BREACH;
        }

        let fused_velocity = if frame.validity_mask & RTVLAS_SENSOR_INERTIAL != 0 {
            frame.velocity_ned_mps
        } else if frame.validity_mask & RTVLAS_SENSOR_GPS != 0 {
            frame.gps_velocity_ned_mps
        } else {
            [0.0; 3]
        };

        let speed = norm3(fused_velocity);
        output.speed_mps = speed;

        let accel_from_frame = norm3(frame.accel_body_mps2);
        let derived_accel = self
            .previous_frame
            .as_ref()
            .and_then(|prev| {
                let dt = dt_seconds(prev.timestamp_micros, frame.timestamp_micros);
                if dt > 0.0 {
                    let dv = [
                        fused_velocity[0] - prev.velocity_ned_mps[0],
                        fused_velocity[1] - prev.velocity_ned_mps[1],
                        fused_velocity[2] - prev.velocity_ned_mps[2],
                    ];
                    Some(norm3(dv) / dt)
                } else {
                    None
                }
            })
            .unwrap_or(0.0);
        let acceleration = accel_from_frame.max(derived_accel);
        output.acceleration_mps2 = acceleration;

        let angular_rate = norm3(frame.gyro_body_rad_s);

        if speed > limits.max_speed_mps {
            major_violation_mask |= RTVLAS_VIOLATION_SPEED;
        }
        if acceleration > limits.max_accel_mps2 {
            major_violation_mask |= RTVLAS_VIOLATION_ACCELERATION;
        }
        if angular_rate > limits.max_angular_rate_rad_s {
            major_violation_mask |= RTVLAS_VIOLATION_ANGULAR_RATE;
        }

        if has_pair(frame, RTVLAS_SENSOR_INERTIAL, RTVLAS_SENSOR_GPS) && self.previous_frame.is_some() {
            let velocity_delta = norm3(diff3(frame.velocity_ned_mps, frame.gps_velocity_ned_mps));
            let position_delta = norm3(diff3(frame.position_ned_m, frame.gps_position_ned_m));
            residuals[0] = velocity_delta + position_delta * 0.012;
            if residuals[0] > 3.5 {
                anomaly_mask |= RTVLAS_ANOMALY_INERTIAL_GPS;
            }
        }

        if has_pair(frame, RTVLAS_SENSOR_BARO, RTVLAS_SENSOR_LIDAR) {
            residuals[1] = (frame.baro_alt_m - frame.lidar_alt_m).abs();
            if residuals[1] > 2.0 {
                anomaly_mask |= RTVLAS_ANOMALY_BARO_LIDAR;
            }
        }

        if has_pair(frame, RTVLAS_SENSOR_AIRSPEED, RTVLAS_SENSOR_INERTIAL)
            || has_pair(frame, RTVLAS_SENSOR_AIRSPEED, RTVLAS_SENSOR_GPS)
        {
            let horizontal_speed = norm2([fused_velocity[0], fused_velocity[1]]);
            residuals[2] = (frame.airspeed_mps - horizontal_speed).abs();
            if residuals[2] > 3.0 {
                anomaly_mask |= RTVLAS_ANOMALY_AIRSPEED_BODY;
            }
        }

        if has_pair(frame, RTVLAS_SENSOR_OPTICAL_FLOW, RTVLAS_SENSOR_LIDAR) {
            let flow_mag = norm2(frame.optical_flow_rad_s);
            let reference_alt = frame.lidar_alt_m.max(1.0);
            let expected_flow = norm2([fused_velocity[0], fused_velocity[1]]) / reference_alt;
            residuals[3] = (flow_mag - expected_flow).abs();
            if residuals[3] > 0.45 {
                anomaly_mask |= RTVLAS_ANOMALY_OPTICAL_FLOW;
            }
        }

        if has_pair(frame, RTVLAS_SENSOR_THERMAL, RTVLAS_SENSOR_INERTIAL) {
            let power_denominator = frame.motor_power_w.abs().max(50.0);
            residuals[4] = ((frame.thermal_load_w - frame.motor_power_w).abs() / power_denominator)
                .clamp(0.0, 2.0);
            if residuals[4] > 0.35 {
                anomaly_mask |= RTVLAS_ANOMALY_THERMAL_POWER;
            }
        }

        if frame.validity_mask & RTVLAS_SENSOR_GPS != 0 {
            let hdop_penalty = (frame.gps_hdop - 1.5).max(0.0);
            let sat_penalty = if frame.satellite_count < 6 {
                (6 - frame.satellite_count) as f32 * 0.5
            } else {
                0.0
            };
            residuals[5] = hdop_penalty + sat_penalty;
            if residuals[5] > 2.0 {
                anomaly_mask |= RTVLAS_ANOMALY_GPS_QUALITY;
            }
        }

        if frame.command_validity_mask & RTVLAS_COMMAND_VELOCITY != 0 {
            let commanded_speed = norm3(frame.commanded_velocity_ned_mps);
            let velocity_track_error =
                norm3(diff3(fused_velocity, frame.commanded_velocity_ned_mps));
            command_track_error += velocity_track_error;

            let speed_excess_ratio =
                (commanded_speed - limits.max_speed_mps).max(0.0) / limits.max_speed_mps.max(1.0);
            let commanded_vertical_speed = frame.commanded_velocity_ned_mps[2].abs();
            let climb_from_velocity_ratio = (commanded_vertical_speed - limits.max_climb_rate_mps)
                .max(0.0)
                / limits.max_climb_rate_mps.max(1.0);
            command_envelope_score = command_envelope_score
                .max(speed_excess_ratio)
                .max(climb_from_velocity_ratio);
        }

        if frame.command_validity_mask & RTVLAS_COMMAND_HEADING != 0 {
            if norm2([fused_velocity[0], fused_velocity[1]]) > 1.0 {
                let actual_heading_rad = heading_from_velocity(fused_velocity);
                command_track_error += angular_diff(frame.commanded_heading_rad, actual_heading_rad) * 2.0;
            }

            if let Some(previous_frame) = self.previous_frame.as_ref() {
                if previous_frame.command_validity_mask & RTVLAS_COMMAND_HEADING != 0 {
                    let dt = dt_seconds(previous_frame.timestamp_micros, frame.timestamp_micros);
                    if dt > 0.0 {
                        command_heading_rate = angular_diff(
                            frame.commanded_heading_rad,
                            previous_frame.commanded_heading_rad,
                        ) / dt;
                        let heading_rate_ratio = (command_heading_rate
                            - limits.max_angular_rate_rad_s)
                            .max(0.0)
                            / limits.max_angular_rate_rad_s.max(1.0);
                        command_envelope_score =
                            command_envelope_score.max(heading_rate_ratio);
                    }
                }
            }
        }

        if frame.command_validity_mask & RTVLAS_COMMAND_CLIMB != 0 {
            command_track_error +=
                (frame.commanded_climb_rate_mps - fused_velocity[2]).abs() * 0.75;
            let climb_rate_ratio = (frame.commanded_climb_rate_mps.abs()
                - limits.max_climb_rate_mps)
                .max(0.0)
                / limits.max_climb_rate_mps.max(1.0);
            command_envelope_score = command_envelope_score.max(climb_rate_ratio);
        }

        if frame.command_validity_mask & RTVLAS_COMMAND_CORRIDOR != 0 {
            corridor_excess_m = (frame.corridor_error_m - frame.corridor_half_width_m.max(0.5))
                .max(0.0);
        }

        residuals[6] = command_track_error;
        residuals[7] = command_envelope_score * 5.0;
        residuals[8] = corridor_excess_m;

        if residuals[6] > 4.0 {
            anomaly_mask |= RTVLAS_ANOMALY_COMMAND_TRACK;
        }
        if residuals[7] > 0.5 {
            anomaly_mask |= RTVLAS_ANOMALY_COMMAND_ENVELOPE;
        }
        if residuals[8] > 1.0 {
            anomaly_mask |= RTVLAS_ANOMALY_CORRIDOR;
        }
        if residuals[7] > 1.0 {
            major_violation_mask |= RTVLAS_VIOLATION_COMMAND_FEASIBILITY;
        }
        if residuals[8] > 3.0 {
            major_violation_mask |= RTVLAS_VIOLATION_CORRIDOR_BREACH;
        }

        if anomaly_mask.count_ones() >= 2 {
            major_violation_mask |= RTVLAS_VIOLATION_SENSOR_CONSENSUS;
        }

        let replay_score = self.update_replay(frame);
        output.replay_score = replay_score;
        if replay_score > 0.72 {
            major_violation_mask |= RTVLAS_VIOLATION_REPLAY;
        }

        let residual_peak = max_normalized_residual(residuals);
        let major_penalty = if major_violation_mask == 0 {
            0.0
        } else {
            0.25 + 0.08 * major_violation_mask.count_ones() as f32
        };
        self.consensus
            .push(residual_peak, replay_score, major_violation_mask != 0);

        self.risk_score = ((1.0 - RISK_ALPHA) * self.risk_score
            + RISK_ALPHA * (residual_peak.max(replay_score) + major_penalty))
            .clamp(0.0, 1.5);
        output.risk_score = self.risk_score;

        let consensus_reject = self.consensus.consensus_reject();
        let consensus_flag = self.consensus.ready()
            && (self.consensus.mean_residual() > 0.24
                || self.consensus.violation_count() >= 2
                || self.consensus.mean_replay() > 0.42);

        output.decision = if major_violation_mask & RTVLAS_VIOLATION_SENSOR_BLACKOUT != 0 {
            RTVLAS_DECISION_BLACKOUT
        } else if consensus_reject
            || (self.risk_score >= limits.risk_reject_threshold && self.consensus.ready())
        {
            RTVLAS_DECISION_REJECT
        } else if self.risk_score >= limits.risk_flag_threshold
            || anomaly_mask != 0
            || consensus_flag
        {
            RTVLAS_DECISION_FLAG
        } else {
            RTVLAS_DECISION_ACCEPT
        };

        output.anomaly_mask = anomaly_mask;
        output.major_violation_mask = major_violation_mask;
        output.residuals = residuals;
        output.attestation_hmac = self.compute_attestation(frame, &output);
        let residual_score = max_normalized_residual(residuals);
        let gps_trusted = frame.validity_mask & RTVLAS_SENSOR_GPS != 0
            && output.decision == RTVLAS_DECISION_ACCEPT
            && anomaly_mask & (RTVLAS_ANOMALY_INERTIAL_GPS | RTVLAS_ANOMALY_GPS_QUALITY) == 0
            && major_violation_mask == 0;
        let recovery_trace = self
            .recovery
            .update(frame, output.decision, gps_trusted, self.risk_score);
        let health_mask =
            self.compute_health_mask(frame, consensus_reject, output.attestation_hmac);
        self.last_health_mask = health_mask;
        self.last_trace = FrameTrace {
            frame_id: frame.frame_id,
            timestamp_micros: frame.timestamp_micros,
            decision: output.decision,
            command_validity_mask: frame.command_validity_mask,
            trust_score: self.current_trust_score(),
            risk_score: output.risk_score,
            residual_peak: residual_score,
            rolling_mean_residual: self.consensus.mean_residual(),
            window_variance: self.consensus.variance_residual(),
            dynamic_threshold: self.consensus.dynamic_threshold(),
            replay_score,
            command_track_error,
            command_envelope_score: residuals[7],
            command_heading_rate_rad_s: command_heading_rate,
            corridor_excess_m,
            health_mask,
            temporal_status,
            temporal_skew_us: self.temporal.last_skew_us,
            simulated_severity: recovery_trace.severity,
            reject_streak: recovery_trace.reject_streak,
            recovery_active: recovery_trace.active,
            recovery_estimate_ned_m: recovery_trace.estimate_ned_m,
            attestation_heartbeat: output.attestation_hmac,
        };
        self.previous_frame = Some(*frame);
        output
    }

    pub fn current_trust_score(&self) -> f32 {
        (1.0 - self.risk_score.clamp(0.0, 1.0)).clamp(0.0, 1.0)
    }

    pub fn session_hash(&self) -> [u8; 32] {
        self.chain_hash
    }

    pub fn health_mask(&self) -> u32 {
        self.last_health_mask
    }

    pub fn temporal_status(&self) -> u32 {
        self.last_temporal_status
    }

    pub fn simulated_severity(&self) -> u32 {
        self.recovery.severity()
    }

    pub fn recovery_estimate(&self) -> RtvlasRecoveryEstimate {
        self.recovery.estimate()
    }

    pub fn last_trace(&self) -> FrameTrace {
        self.last_trace
    }

    fn update_replay(&mut self, frame: &RtvlasFrameInput) -> f32 {
        if frame.validity_mask & RTVLAS_SENSOR_GPS != 0 {
            if let Some(last) = self.replay.last_gps_position {
                let step = norm3(diff3(frame.gps_position_ned_m, last));
                self.replay.gps_step_window.push(step);
            }
            self.replay.last_gps_position = Some(frame.gps_position_ned_m);
        }

        if frame.validity_mask & RTVLAS_SENSOR_INERTIAL != 0 {
            self.replay
                .accel_mag_window
                .push(norm3(frame.accel_body_mps2));
        }

        let gps_var = self.replay.gps_step_window.variance();
        let accel_var = self.replay.accel_mag_window.variance();
        let repeated = self
            .replay
            .gps_step_window
            .repeated_run_score()
            .max(self.replay.accel_mag_window.repeated_run_score());
        let near_zero_motion = if self.replay.gps_step_window.len >= 6 && gps_var < 1.0e-6 {
            0.45
        } else {
            0.0
        };
        let variance_ratio_score = if accel_var > 1.0e-4 {
            (1.0 - (gps_var / accel_var).clamp(0.0, 1.0)).clamp(0.0, 1.0) * 0.35
        } else {
            0.0
        };
        (near_zero_motion + 0.45 * repeated + variance_ratio_score).clamp(0.0, 1.0)
    }

    fn compute_attestation(
        &mut self,
        frame: &RtvlasFrameInput,
        output: &RtvlasFrameOutput,
    ) -> [u8; 32] {
        let mut mac = HmacSha256::new_from_slice(&self.chain_key).expect("valid HMAC key");
        mac.update(&self.chain_hash);
        mac.update(&frame.timestamp_micros.to_le_bytes());
        mac.update(&frame.frame_id.to_le_bytes());
        mac.update(&frame.validity_mask.to_le_bytes());
        mac.update(&frame.command_validity_mask.to_le_bytes());
        for value in frame.position_ned_m {
            mac.update(&value.to_le_bytes());
        }
        for value in frame.velocity_ned_mps {
            mac.update(&value.to_le_bytes());
        }
        for value in frame.commanded_velocity_ned_mps {
            mac.update(&value.to_le_bytes());
        }
        mac.update(&frame.commanded_heading_rad.to_le_bytes());
        mac.update(&frame.commanded_climb_rate_mps.to_le_bytes());
        mac.update(&frame.corridor_error_m.to_le_bytes());
        mac.update(&frame.corridor_half_width_m.to_le_bytes());
        mac.update(&output.decision.to_le_bytes());
        mac.update(&output.anomaly_mask.to_le_bytes());
        mac.update(&output.major_violation_mask.to_le_bytes());
        mac.update(&output.risk_score.to_le_bytes());
        let bytes = mac.finalize().into_bytes();
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&bytes);
        self.chain_hash = hash;
        hash
    }

    pub fn compute_event_hmac(
        &self,
        frame_id: u64,
        residual_score: f32,
        decision: u32,
    ) -> [u8; 32] {
        let mut mac = HmacSha256::new_from_slice(&self.chain_key).expect("valid HMAC key");
        mac.update(b"proof_event_v1");
        mac.update(&self.chain_hash);
        mac.update(&frame_id.to_le_bytes());
        mac.update(&residual_score.to_le_bytes());
        mac.update(&decision.to_le_bytes());
        let bytes = mac.finalize().into_bytes();
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&bytes);
        hash
    }

    fn compute_health_mask(
        &self,
        frame: &RtvlasFrameInput,
        consensus_reject: bool,
        attestation: [u8; 32],
    ) -> u32 {
        let mut mask = 0u32;
        if frame.validity_mask & RTVLAS_SENSOR_GPS != 0 {
            mask |= RTVLAS_HEALTH_GPS_ACTIVE;
        }
        if frame.validity_mask & RTVLAS_SENSOR_INERTIAL != 0 {
            mask |= RTVLAS_HEALTH_IMU_ACTIVE;
        }
        if frame.command_validity_mask != 0 {
            mask |= RTVLAS_HEALTH_COMMAND_ACTIVE;
        }
        if attestation == self.chain_hash && !self.chain_hash.iter().all(|byte| *byte == 0) {
            mask |= RTVLAS_HEALTH_HMAC_CHAIN_VALID;
        }
        if self.consensus.stable() && !consensus_reject {
            mask |= RTVLAS_HEALTH_CONSENSUS_STABLE;
        }
        mask
    }
}

pub unsafe fn cstr_to_path<'a>(path: *const c_char) -> Option<&'a Path> {
    if path.is_null() {
        return None;
    }
    // SAFETY: caller must provide a valid NUL-terminated string.
    let cstr = unsafe { CStr::from_ptr(path) };
    cstr.to_str().ok().map(Path::new)
}

fn norm2(v: [f32; 2]) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

fn norm3(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn heading_from_velocity(v: [f32; 3]) -> f32 {
    v[1].atan2(v[0])
}

fn angular_diff(a: f32, b: f32) -> f32 {
    let mut delta = (a - b).abs();
    let two_pi = core::f32::consts::PI * 2.0;
    while delta > core::f32::consts::PI {
        delta = (two_pi - delta).abs();
    }
    delta
}

fn diff3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dt_seconds(previous_micros: u64, current_micros: u64) -> f32 {
    if current_micros <= previous_micros {
        0.0
    } else {
        (current_micros - previous_micros) as f32 / 1_000_000.0
    }
}

fn abs_diff_u64(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { b - a }
}

fn has_pair(frame: &RtvlasFrameInput, first: u32, second: u32) -> bool {
    frame.validity_mask & first != 0 && frame.validity_mask & second != 0
}

fn max_normalized_residual(residuals: [f32; 9]) -> f32 {
    let normalized = [
        residuals[0] / 6.0,
        residuals[1] / 4.0,
        residuals[2] / 5.0,
        residuals[3] / 0.8,
        residuals[4] / 0.7,
        residuals[5] / 3.0,
        residuals[6] / 6.0,
        residuals[7] / 1.2,
        residuals[8] / 6.0,
    ];
    normalized
        .iter()
        .copied()
        .fold(0.0f32, |acc, value| acc.max(value))
        .clamp(0.0, 1.0)
}

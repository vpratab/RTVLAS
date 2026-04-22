// SPDX-License-Identifier: Apache-2.0
//
// Copyright (c) 2025 RTVLAS contributors

use crate::types::{
    RTVLAS_DECISION_BLACKOUT, RTVLAS_DECISION_FLAG, RTVLAS_DECISION_REJECT,
    RTVLAS_SENSOR_GPS, RTVLAS_SIM_SEVERITY_CRITICAL, RTVLAS_SIM_SEVERITY_INSIGNIFICANT,
    RTVLAS_SIM_SEVERITY_MAJOR, RTVLAS_SIM_SEVERITY_MINOR, RTVLAS_SIM_SEVERITY_MODERATE,
    RtvlasFrameInput, RtvlasRecoveryEstimate,
};

const RECOVERY_REJECT_STREAK: u32 = 3;

#[derive(Clone, Copy, Debug, Default)]
pub struct RecoveryTrace {
    pub active: bool,
    pub reject_streak: u32,
    pub severity: u32,
    pub estimate_ned_m: [f32; 3],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RecoverySim {
    last_timestamp_micros: u64,
    last_good_gps_ned_m: Option<[f32; 3]>,
    estimate_ned_m: [f32; 3],
    inertial_velocity_ned_mps: [f32; 3],
    reject_streak: u32,
    active: bool,
    severity: u32,
}

impl RecoverySim {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(
        &mut self,
        frame: &RtvlasFrameInput,
        decision: u32,
        gps_trusted: bool,
        risk_score: f32,
    ) -> RecoveryTrace {
        let dt = if self.last_timestamp_micros == 0 || frame.timestamp_micros <= self.last_timestamp_micros
        {
            0.0
        } else {
            (frame.timestamp_micros - self.last_timestamp_micros) as f32 / 1_000_000.0
        };

        if gps_trusted && frame.validity_mask & RTVLAS_SENSOR_GPS != 0 {
            self.last_good_gps_ned_m = Some(frame.gps_position_ned_m);
            self.estimate_ned_m = frame.gps_position_ned_m;
            self.inertial_velocity_ned_mps = frame.velocity_ned_mps;
            self.active = false;
            self.reject_streak = 0;
        } else if decision == RTVLAS_DECISION_REJECT || decision == RTVLAS_DECISION_BLACKOUT {
            self.reject_streak = self.reject_streak.saturating_add(1);
            if self.reject_streak >= RECOVERY_REJECT_STREAK {
                self.active = self.last_good_gps_ned_m.is_some();
            }
        } else {
            self.reject_streak = 0;
            self.active = false;
        }

        if self.last_good_gps_ned_m.is_some() && !gps_trusted && dt > 0.0 {
            let accel = frame.accel_body_mps2;
            self.inertial_velocity_ned_mps = frame.velocity_ned_mps;
            let mut axis = 0usize;
            while axis < 3 {
                self.estimate_ned_m[axis] +=
                    self.inertial_velocity_ned_mps[axis] * dt + 0.5 * accel[axis] * dt * dt;
                axis += 1;
            }
        } else if !self.active {
            self.inertial_velocity_ned_mps = frame.velocity_ned_mps;
        }

        self.severity = classify_severity(decision, self.reject_streak, self.active, risk_score);
        self.last_timestamp_micros = frame.timestamp_micros;
        RecoveryTrace {
            active: self.active,
            reject_streak: self.reject_streak,
            severity: self.severity,
            estimate_ned_m: self.estimate_ned_m,
        }
    }

    pub fn severity(&self) -> u32 {
        self.severity
    }

    pub fn estimate(&self) -> RtvlasRecoveryEstimate {
        RtvlasRecoveryEstimate {
            active: u32::from(self.active),
            position_ned_m: self.estimate_ned_m,
        }
    }
}

fn classify_severity(decision: u32, reject_streak: u32, recovery_active: bool, risk_score: f32) -> u32 {
    if decision == RTVLAS_DECISION_BLACKOUT {
        return RTVLAS_SIM_SEVERITY_CRITICAL;
    }
    if recovery_active && reject_streak >= RECOVERY_REJECT_STREAK + 4 {
        return RTVLAS_SIM_SEVERITY_CRITICAL;
    }
    if recovery_active {
        return RTVLAS_SIM_SEVERITY_MAJOR;
    }
    if decision == RTVLAS_DECISION_REJECT || risk_score >= 0.82 {
        return RTVLAS_SIM_SEVERITY_MODERATE;
    }
    if decision == RTVLAS_DECISION_FLAG || risk_score >= 0.52 {
        return RTVLAS_SIM_SEVERITY_MINOR;
    }
    RTVLAS_SIM_SEVERITY_INSIGNIFICANT
}

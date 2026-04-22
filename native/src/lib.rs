// SPDX-License-Identifier: Apache-2.0
//
// Copyright (c) 2025 RTVLAS contributors

mod agent;
mod engine;
mod logging;
mod recovery_sim;
mod types;

use std::ffi::c_char;
use std::ptr;

pub use agent::RtvlasEngine;
pub use engine::{FrameTrace, RtvlasCore};
pub use types::*;

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_engine_create() -> *mut RtvlasEngine {
    Box::into_raw(Box::new(RtvlasEngine::new()))
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_engine_destroy(engine: *mut RtvlasEngine) {
    if engine.is_null() {
        return;
    }
    // SAFETY: `engine` was allocated by `Box::into_raw` in `rtvlas_engine_create`.
    unsafe {
        drop(Box::from_raw(engine));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_default_limits() -> RtvlasPlatformLimits {
    RtvlasPlatformLimits::default()
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_api_version() -> u32 {
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_get_version_info() -> RtvlasVersionInfo {
    RtvlasVersionInfo::default()
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_get_build_metadata() -> RtvlasBuildMetadata {
    RtvlasBuildMetadata::default()
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_engine_set_proof_log_path(
    engine: *mut RtvlasEngine,
    path: *const c_char,
) -> u32 {
    if engine.is_null() || path.is_null() {
        return RTVLAS_STATUS_INVALID_ARGUMENT;
    }

    // SAFETY: pointers validated above; path must be NUL-terminated by caller.
    let result = unsafe {
        let Some(proof_path) = engine::cstr_to_path(path) else {
            return RTVLAS_STATUS_INVALID_ARGUMENT;
        };
        (&mut *engine).set_proof_log_path(proof_path)
    };
    match result {
        Ok(()) => RTVLAS_STATUS_OK,
        Err(_) => RTVLAS_STATUS_INVALID_ARGUMENT,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_engine_set_trace_export_path(
    engine: *mut RtvlasEngine,
    path: *const c_char,
) -> u32 {
    if engine.is_null() || path.is_null() {
        return RTVLAS_STATUS_INVALID_ARGUMENT;
    }

    let result = unsafe {
        let Some(trace_path) = engine::cstr_to_path(path) else {
            return RTVLAS_STATUS_INVALID_ARGUMENT;
        };
        (&mut *engine).set_trace_export_path(trace_path)
    };
    match result {
        Ok(()) => RTVLAS_STATUS_OK,
        Err(_) => RTVLAS_STATUS_INVALID_ARGUMENT,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_engine_get_session_hash(
    engine: *const RtvlasEngine,
    out_hash: *mut u8,
    out_len: usize,
) -> u32 {
    if engine.is_null() || out_hash.is_null() || out_len < 32 {
        return RTVLAS_STATUS_INVALID_ARGUMENT;
    }

    // SAFETY: pointers validated above and destination length checked.
    unsafe {
        let hash = (&*engine).session_hash();
        ptr::copy_nonoverlapping(hash.as_ptr(), out_hash, 32);
    }
    RTVLAS_STATUS_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_engine_get_trust_score(engine: *const RtvlasEngine) -> f32 {
    if engine.is_null() {
        return 0.0;
    }
    // SAFETY: pointer validated above and accessed read-only.
    unsafe { (&*engine).current_trust_score() }
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_engine_get_health(engine: *const RtvlasEngine) -> u32 {
    if engine.is_null() {
        return 0;
    }
    unsafe { (&*engine).health_mask() }
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_get_temporal_status(engine: *const RtvlasEngine) -> u32 {
    if engine.is_null() {
        return 0;
    }
    unsafe { (&*engine).temporal_status() }
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_get_simulated_severity(engine: *const RtvlasEngine) -> u32 {
    if engine.is_null() {
        return 0;
    }
    unsafe { (&*engine).simulated_severity() }
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_get_recovery_estimate(
    engine: *const RtvlasEngine,
) -> RtvlasRecoveryEstimate {
    if engine.is_null() {
        return RtvlasRecoveryEstimate::default();
    }
    unsafe { (&*engine).recovery_estimate() }
}

#[unsafe(no_mangle)]
pub extern "C" fn rtvlas_engine_process(
    engine: *mut RtvlasEngine,
    frame: *const RtvlasFrameInput,
    limits: *const RtvlasPlatformLimits,
    out: *mut RtvlasFrameOutput,
) -> u32 {
    if engine.is_null() || frame.is_null() || out.is_null() {
        return RTVLAS_STATUS_INVALID_ARGUMENT;
    }

    let platform_limits = if limits.is_null() {
        RtvlasPlatformLimits::default()
    } else {
        // SAFETY: non-null pointer validated above, read-only copy.
        unsafe { ptr::read(limits) }
    };

    // SAFETY: pointers validated above and used only for this call.
    let result = unsafe { (&mut *engine).process(&*frame, &platform_limits) };
    // SAFETY: output pointer validated above and points to writable memory.
    unsafe {
        ptr::write(out, result);
    }
    RTVLAS_STATUS_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_frame() -> RtvlasFrameInput {
        RtvlasFrameInput {
            timestamp_micros: 1_000_000,
            frame_id: 1,
            validity_mask: RTVLAS_SENSOR_GPS
                | RTVLAS_SENSOR_INERTIAL
                | RTVLAS_SENSOR_AIRSPEED
                | RTVLAS_SENSOR_BARO
                | RTVLAS_SENSOR_LIDAR
                | RTVLAS_SENSOR_THERMAL,
            velocity_ned_mps: [12.0, 0.0, 0.0],
            gps_velocity_ned_mps: [12.2, 0.0, 0.0],
            accel_body_mps2: [1.0, 0.0, 0.0],
            airspeed_mps: 12.1,
            baro_alt_m: 110.0,
            lidar_alt_m: 109.5,
            thermal_load_w: 170.0,
            motor_power_w: 180.0,
            gps_hdop: 0.8,
            satellite_count: 11,
            command_validity_mask: RTVLAS_COMMAND_VELOCITY
                | RTVLAS_COMMAND_HEADING
                | RTVLAS_COMMAND_CLIMB
                | RTVLAS_COMMAND_CORRIDOR,
            commanded_velocity_ned_mps: [12.0, 0.0, 0.0],
            commanded_heading_rad: 0.0,
            commanded_climb_rate_mps: 0.0,
            corridor_error_m: 0.6,
            corridor_half_width_m: 4.0,
            ..RtvlasFrameInput::default()
        }
    }

    #[test]
    fn persistent_speed_limit_violation_rejects() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits {
            max_speed_mps: 20.0,
            ..RtvlasPlatformLimits::default()
        };
        let mut output = RtvlasFrameOutput::default();
        for i in 0..6 {
            let mut frame = base_frame();
            frame.frame_id = i;
            frame.timestamp_micros = 1_000_000 + i * 100_000;
            frame.velocity_ned_mps = [45.0, 0.0, 0.0];
            frame.gps_velocity_ned_mps = [45.0, 0.0, 0.0];
            output = engine.process(&frame, &limits);
        }
        assert_eq!(output.decision, RTVLAS_DECISION_REJECT);
        assert_ne!(output.major_violation_mask & RTVLAS_VIOLATION_SPEED, 0);
    }

    #[test]
    fn persistent_sensor_mismatch_raises_risk() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        let mut i = 0u64;
        let mut output = RtvlasFrameOutput::default();
        while i < 6 {
            let mut frame = base_frame();
            frame.frame_id = i;
            frame.timestamp_micros = 1_000_000 + i * 100_000;
            frame.velocity_ned_mps = [0.0, 0.0, 0.0];
            frame.gps_velocity_ned_mps = [8.0, 0.0, 0.0];
            output = engine.process(&frame, &limits);
            i += 1;
        }
        assert!(output.risk_score >= limits.risk_flag_threshold);
        assert_ne!(
            output.major_violation_mask & RTVLAS_VIOLATION_SENSOR_CONSENSUS,
            0
        );
    }

    #[test]
    fn replay_pattern_is_scored() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        let mut i = 0u64;
        let mut output = RtvlasFrameOutput::default();
        while i < 12 {
            let mut frame = base_frame();
            frame.frame_id = i;
            frame.timestamp_micros = 2_000_000 + i * 100_000;
            frame.gps_position_ned_m = [100.0 + (i % 2) as f32, 0.0, 0.0];
            frame.accel_body_mps2 = [0.0, 0.0, 0.0];
            output = engine.process(&frame, &limits);
            i += 1;
        }
        assert!(output.replay_score > 0.25);
    }

    #[test]
    fn attestation_chain_mutates_each_frame() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        let first = engine.process(&base_frame(), &limits);
        let mut next = base_frame();
        next.frame_id = 2;
        next.timestamp_micros += 100_000;
        let second = engine.process(&next, &limits);
        assert_ne!(first.attestation_hmac, second.attestation_hmac);
    }

    #[test]
    fn trust_score_drops_after_repeated_faults() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        for i in 0..8 {
            let mut frame = base_frame();
            frame.frame_id = i;
            frame.timestamp_micros = 1_000_000 + i * 100_000;
            frame.velocity_ned_mps = [0.0, 0.0, 0.0];
            frame.gps_velocity_ned_mps = [9.0, 0.0, 0.0];
            let _ = engine.process(&frame, &limits);
        }
        assert!(engine.current_trust_score() < 0.5);
    }

    #[test]
    fn single_frame_glitch_only_flags_not_rejects() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        let mut last = RTVLAS_DECISION_ACCEPT;
        for i in 0..6 {
            let mut frame = base_frame();
            frame.frame_id = i;
            frame.timestamp_micros = 2_000_000 + i * 100_000;
            if i == 3 {
                frame.gps_velocity_ned_mps = [18.0, 0.0, 0.0];
            }
            last = engine.process(&frame, &limits).decision;
        }
        assert_ne!(last, RTVLAS_DECISION_REJECT);
    }

    #[test]
    fn health_mask_reports_active_sensors_and_hmac() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        let _ = engine.process(&base_frame(), &limits);
        let mask = engine.health_mask();
        assert_ne!(mask & RTVLAS_HEALTH_GPS_ACTIVE, 0);
        assert_ne!(mask & RTVLAS_HEALTH_IMU_ACTIVE, 0);
        assert_ne!(mask & RTVLAS_HEALTH_HMAC_CHAIN_VALID, 0);
        assert_ne!(mask & RTVLAS_HEALTH_COMMAND_ACTIVE, 0);
    }

    #[test]
    fn recovery_estimate_activates_after_sustained_reject() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        let mut nominal = base_frame();
        nominal.frame_id = 1;
        nominal.timestamp_micros = 3_000_000;
        nominal.gps_position_ned_m = [10.0, 5.0, 0.0];
        let _ = engine.process(&nominal, &limits);
        let mut output = RtvlasFrameOutput::default();
        for i in 0..8 {
            let mut frame = base_frame();
            frame.frame_id = i + 2;
            frame.timestamp_micros = 3_100_000 + i * 100_000;
            frame.position_ned_m = [i as f32, 0.0, 0.0];
            frame.velocity_ned_mps = [0.0, 0.0, 0.0];
            frame.gps_position_ned_m = [100.0 + i as f32 * 3.5, 50.0, 0.0];
            frame.gps_velocity_ned_mps = [12.0, 0.0, 0.0];
            output = engine.process(&frame, &limits);
        }
        assert_eq!(output.decision, RTVLAS_DECISION_REJECT);
        assert_eq!(engine.recovery_estimate().active, 1);
        assert!(engine.simulated_severity() >= RTVLAS_SIM_SEVERITY_MAJOR);
    }

    #[test]
    fn temporal_breach_sets_status_bit() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        let _ = engine.process(&base_frame(), &limits);
        let mut shifted = base_frame();
        shifted.frame_id = 2;
        shifted.timestamp_micros = 1_500_000;
        let output = engine.process(&shifted, &limits);
        assert_ne!(
            output.major_violation_mask & RTVLAS_VIOLATION_TEMPORAL_BREACH,
            0
        );
        assert_ne!(engine.temporal_status() & RTVLAS_TEMPORAL_BREACH, 0);
    }

    #[test]
    fn infeasible_command_stream_rejects() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits {
            max_speed_mps: 40.0,
            max_climb_rate_mps: 6.0,
            ..RtvlasPlatformLimits::default()
        };
        let mut output = RtvlasFrameOutput::default();
        for i in 0..6 {
            let mut frame = base_frame();
            frame.frame_id = i + 1;
            frame.timestamp_micros = 4_000_000 + i * 100_000;
            frame.commanded_velocity_ned_mps = [58.0, 0.0, 10.0];
            frame.commanded_climb_rate_mps = 10.0;
            frame.commanded_heading_rad = if i % 2 == 0 { 1.4 } else { -1.4 };
            output = engine.process(&frame, &limits);
        }
        assert_eq!(output.decision, RTVLAS_DECISION_REJECT);
        assert_ne!(
            output.major_violation_mask & RTVLAS_VIOLATION_COMMAND_FEASIBILITY,
            0
        );
    }

    #[test]
    fn corridor_breach_is_detected() {
        let mut engine = RtvlasEngine::new();
        let limits = RtvlasPlatformLimits::default();
        let mut output = RtvlasFrameOutput::default();
        for i in 0..8 {
            let mut frame = base_frame();
            frame.frame_id = i + 1;
            frame.timestamp_micros = 5_000_000 + i * 100_000;
            if i >= 2 {
                frame.corridor_error_m = 8.5;
            }
            output = engine.process(&frame, &limits);
        }
        assert_eq!(output.decision, RTVLAS_DECISION_REJECT);
        assert_ne!(
            output.major_violation_mask & RTVLAS_VIOLATION_CORRIDOR_BREACH,
            0
        );
    }
}

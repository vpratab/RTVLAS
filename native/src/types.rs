pub const RTVLAS_SENSOR_GPS: u32 = 1 << 0;
pub const RTVLAS_SENSOR_INERTIAL: u32 = 1 << 1;
pub const RTVLAS_SENSOR_OPTICAL_FLOW: u32 = 1 << 2;
pub const RTVLAS_SENSOR_AIRSPEED: u32 = 1 << 3;
pub const RTVLAS_SENSOR_BARO: u32 = 1 << 4;
pub const RTVLAS_SENSOR_LIDAR: u32 = 1 << 5;
pub const RTVLAS_SENSOR_THERMAL: u32 = 1 << 6;

pub const RTVLAS_STATUS_OK: u32 = 0;
pub const RTVLAS_STATUS_INVALID_ARGUMENT: u32 = 1;

pub const RTVLAS_HEALTH_GPS_ACTIVE: u32 = 1 << 0;
pub const RTVLAS_HEALTH_IMU_ACTIVE: u32 = 1 << 1;
pub const RTVLAS_HEALTH_HMAC_CHAIN_VALID: u32 = 1 << 2;
pub const RTVLAS_HEALTH_CONSENSUS_STABLE: u32 = 1 << 3;
pub const RTVLAS_HEALTH_COMMAND_ACTIVE: u32 = 1 << 4;

pub const RTVLAS_TEMPORAL_CLOCK_VALID: u32 = 1 << 0;
pub const RTVLAS_TEMPORAL_STABLE: u32 = 1 << 1;
pub const RTVLAS_TEMPORAL_BREACH: u32 = 1 << 2;

pub const RTVLAS_SIM_SEVERITY_INSIGNIFICANT: u32 = 0;
pub const RTVLAS_SIM_SEVERITY_MINOR: u32 = 1;
pub const RTVLAS_SIM_SEVERITY_MODERATE: u32 = 2;
pub const RTVLAS_SIM_SEVERITY_MAJOR: u32 = 3;
pub const RTVLAS_SIM_SEVERITY_CRITICAL: u32 = 4;

pub const RTVLAS_DECISION_ACCEPT: u32 = 0;
pub const RTVLAS_DECISION_FLAG: u32 = 1;
pub const RTVLAS_DECISION_REJECT: u32 = 2;
pub const RTVLAS_DECISION_BLACKOUT: u32 = 3;

pub const RTVLAS_VIOLATION_SPEED: u32 = 1 << 0;
pub const RTVLAS_VIOLATION_ACCELERATION: u32 = 1 << 1;
pub const RTVLAS_VIOLATION_ANGULAR_RATE: u32 = 1 << 2;
pub const RTVLAS_VIOLATION_SENSOR_CONSENSUS: u32 = 1 << 3;
pub const RTVLAS_VIOLATION_REPLAY: u32 = 1 << 4;
pub const RTVLAS_VIOLATION_SENSOR_BLACKOUT: u32 = 1 << 5;
pub const RTVLAS_VIOLATION_TEMPORAL_BREACH: u32 = 1 << 6;
pub const RTVLAS_VIOLATION_COMMAND_FEASIBILITY: u32 = 1 << 7;
pub const RTVLAS_VIOLATION_CORRIDOR_BREACH: u32 = 1 << 8;

pub const RTVLAS_ANOMALY_INERTIAL_GPS: u32 = 1 << 0;
pub const RTVLAS_ANOMALY_BARO_LIDAR: u32 = 1 << 1;
pub const RTVLAS_ANOMALY_AIRSPEED_BODY: u32 = 1 << 2;
pub const RTVLAS_ANOMALY_OPTICAL_FLOW: u32 = 1 << 3;
pub const RTVLAS_ANOMALY_THERMAL_POWER: u32 = 1 << 4;
pub const RTVLAS_ANOMALY_GPS_QUALITY: u32 = 1 << 5;
pub const RTVLAS_ANOMALY_COMMAND_TRACK: u32 = 1 << 6;
pub const RTVLAS_ANOMALY_COMMAND_ENVELOPE: u32 = 1 << 7;
pub const RTVLAS_ANOMALY_CORRIDOR: u32 = 1 << 8;

pub const RTVLAS_COMMAND_VELOCITY: u32 = 1 << 0;
pub const RTVLAS_COMMAND_HEADING: u32 = 1 << 1;
pub const RTVLAS_COMMAND_CLIMB: u32 = 1 << 2;
pub const RTVLAS_COMMAND_CORRIDOR: u32 = 1 << 3;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RtvlasPlatformLimits {
    pub max_speed_mps: f32,
    pub max_accel_mps2: f32,
    pub max_angular_rate_rad_s: f32,
    pub max_climb_rate_mps: f32,
    pub risk_flag_threshold: f32,
    pub risk_reject_threshold: f32,
    pub sensor_blackout_minimum: u32,
}

impl Default for RtvlasPlatformLimits {
    fn default() -> Self {
        Self {
            max_speed_mps: 55.0,
            max_accel_mps2: 28.0,
            max_angular_rate_rad_s: 6.5,
            max_climb_rate_mps: 8.0,
            risk_flag_threshold: 0.52,
            risk_reject_threshold: 0.82,
            sensor_blackout_minimum: 2,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RtvlasFrameInput {
    pub timestamp_micros: u64,
    pub frame_id: u64,
    pub validity_mask: u32,
    pub reserved0: u32,
    pub position_ned_m: [f32; 3],
    pub velocity_ned_mps: [f32; 3],
    pub gps_position_ned_m: [f32; 3],
    pub gps_velocity_ned_mps: [f32; 3],
    pub accel_body_mps2: [f32; 3],
    pub gyro_body_rad_s: [f32; 3],
    pub optical_flow_rad_s: [f32; 2],
    pub airspeed_mps: f32,
    pub baro_alt_m: f32,
    pub lidar_alt_m: f32,
    pub thermal_load_w: f32,
    pub motor_power_w: f32,
    pub gps_hdop: f32,
    pub satellite_count: u16,
    pub reserved1: u16,
    pub command_validity_mask: u32,
    pub commanded_velocity_ned_mps: [f32; 3],
    pub commanded_heading_rad: f32,
    pub commanded_climb_rate_mps: f32,
    pub corridor_error_m: f32,
    pub corridor_half_width_m: f32,
}

impl Default for RtvlasFrameInput {
    fn default() -> Self {
        Self {
            timestamp_micros: 0,
            frame_id: 0,
            validity_mask: 0,
            reserved0: 0,
            position_ned_m: [0.0; 3],
            velocity_ned_mps: [0.0; 3],
            gps_position_ned_m: [0.0; 3],
            gps_velocity_ned_mps: [0.0; 3],
            accel_body_mps2: [0.0; 3],
            gyro_body_rad_s: [0.0; 3],
            optical_flow_rad_s: [0.0; 2],
            airspeed_mps: 0.0,
            baro_alt_m: 0.0,
            lidar_alt_m: 0.0,
            thermal_load_w: 0.0,
            motor_power_w: 0.0,
            gps_hdop: 99.0,
            satellite_count: 0,
            reserved1: 0,
            command_validity_mask: 0,
            commanded_velocity_ned_mps: [0.0; 3],
            commanded_heading_rad: 0.0,
            commanded_climb_rate_mps: 0.0,
            corridor_error_m: 0.0,
            corridor_half_width_m: 0.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RtvlasFrameOutput {
    pub status: u32,
    pub decision: u32,
    pub anomaly_mask: u32,
    pub major_violation_mask: u32,
    pub risk_score: f32,
    pub replay_score: f32,
    pub speed_mps: f32,
    pub acceleration_mps2: f32,
    pub residuals: [f32; 9],
    pub attestation_hmac: [u8; 32],
}

impl Default for RtvlasFrameOutput {
    fn default() -> Self {
        Self {
            status: RTVLAS_STATUS_OK,
            decision: RTVLAS_DECISION_ACCEPT,
            anomaly_mask: 0,
            major_violation_mask: 0,
            risk_score: 0.0,
            replay_score: 0.0,
            speed_mps: 0.0,
            acceleration_mps2: 0.0,
            residuals: [0.0; 9],
            attestation_hmac: [0; 32],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RtvlasVersionInfo {
    pub build_uuid: [u8; 37],
    pub crypto_algorithm: [u8; 16],
}

impl Default for RtvlasVersionInfo {
    fn default() -> Self {
        let mut build_uuid = [0u8; 37];
        let mut crypto_algorithm = [0u8; 16];
        copy_ascii(
            option_env!("RTVLAS_BUILD_UUID").unwrap_or("RTVLAS-DEV-BUILD-0001"),
            &mut build_uuid,
        );
        copy_ascii("HMAC-SHA256", &mut crypto_algorithm);
        Self {
            build_uuid,
            crypto_algorithm,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RtvlasBuildMetadata {
    pub build_timestamp: [u8; 32],
    pub git_hash: [u8; 24],
    pub performance_profile: [u8; 24],
}

impl Default for RtvlasBuildMetadata {
    fn default() -> Self {
        let mut build_timestamp = [0u8; 32];
        let mut git_hash = [0u8; 24];
        let mut performance_profile = [0u8; 24];
        copy_ascii(
            option_env!("RTVLAS_BUILD_TIMESTAMP").unwrap_or("unknown-build-time"),
            &mut build_timestamp,
        );
        copy_ascii(
            option_env!("RTVLAS_GIT_HASH").unwrap_or("unknown-git"),
            &mut git_hash,
        );
        copy_ascii(
            option_env!("RTVLAS_PERFORMANCE_PROFILE").unwrap_or("FAST_FIXED_WINDOW"),
            &mut performance_profile,
        );
        Self {
            build_timestamp,
            git_hash,
            performance_profile,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RtvlasRecoveryEstimate {
    pub active: u32,
    pub position_ned_m: [f32; 3],
}

fn copy_ascii(source: &str, target: &mut [u8]) {
    let bytes = source.as_bytes();
    let max_len = bytes.len().min(target.len().saturating_sub(1));
    target[..max_len].copy_from_slice(&bytes[..max_len]);
    target[max_len] = 0;
}

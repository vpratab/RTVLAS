#ifndef RTVLAS_NATIVE_H
#define RTVLAS_NATIVE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

enum {
  RTVLAS_SENSOR_GPS = 1u << 0,
  RTVLAS_SENSOR_INERTIAL = 1u << 1,
  RTVLAS_SENSOR_OPTICAL_FLOW = 1u << 2,
  RTVLAS_SENSOR_AIRSPEED = 1u << 3,
  RTVLAS_SENSOR_BARO = 1u << 4,
  RTVLAS_SENSOR_LIDAR = 1u << 5,
  RTVLAS_SENSOR_THERMAL = 1u << 6
};

enum {
  RTVLAS_STATUS_OK = 0u,
  RTVLAS_STATUS_INVALID_ARGUMENT = 1u
};

enum {
  RTVLAS_HEALTH_GPS_ACTIVE = 1u << 0,
  RTVLAS_HEALTH_IMU_ACTIVE = 1u << 1,
  RTVLAS_HEALTH_HMAC_CHAIN_VALID = 1u << 2,
  RTVLAS_HEALTH_CONSENSUS_STABLE = 1u << 3,
  RTVLAS_HEALTH_COMMAND_ACTIVE = 1u << 4
};

enum {
  RTVLAS_TEMPORAL_CLOCK_VALID = 1u << 0,
  RTVLAS_TEMPORAL_STABLE = 1u << 1,
  RTVLAS_TEMPORAL_BREACH = 1u << 2
};

enum {
  RTVLAS_SIM_SEVERITY_INSIGNIFICANT = 0u,
  RTVLAS_SIM_SEVERITY_MINOR = 1u,
  RTVLAS_SIM_SEVERITY_MODERATE = 2u,
  RTVLAS_SIM_SEVERITY_MAJOR = 3u,
  RTVLAS_SIM_SEVERITY_CRITICAL = 4u
};

enum {
  RTVLAS_DECISION_ACCEPT = 0u,
  RTVLAS_DECISION_FLAG = 1u,
  RTVLAS_DECISION_REJECT = 2u,
  RTVLAS_DECISION_BLACKOUT = 3u
};

enum {
  RTVLAS_VIOLATION_SPEED = 1u << 0,
  RTVLAS_VIOLATION_ACCELERATION = 1u << 1,
  RTVLAS_VIOLATION_ANGULAR_RATE = 1u << 2,
  RTVLAS_VIOLATION_SENSOR_CONSENSUS = 1u << 3,
  RTVLAS_VIOLATION_REPLAY = 1u << 4,
  RTVLAS_VIOLATION_SENSOR_BLACKOUT = 1u << 5,
  RTVLAS_VIOLATION_TEMPORAL_BREACH = 1u << 6,
  RTVLAS_VIOLATION_COMMAND_FEASIBILITY = 1u << 7,
  RTVLAS_VIOLATION_CORRIDOR_BREACH = 1u << 8
};

enum {
  RTVLAS_ANOMALY_INERTIAL_GPS = 1u << 0,
  RTVLAS_ANOMALY_BARO_LIDAR = 1u << 1,
  RTVLAS_ANOMALY_AIRSPEED_BODY = 1u << 2,
  RTVLAS_ANOMALY_OPTICAL_FLOW = 1u << 3,
  RTVLAS_ANOMALY_THERMAL_POWER = 1u << 4,
  RTVLAS_ANOMALY_GPS_QUALITY = 1u << 5,
  RTVLAS_ANOMALY_COMMAND_TRACK = 1u << 6,
  RTVLAS_ANOMALY_COMMAND_ENVELOPE = 1u << 7,
  RTVLAS_ANOMALY_CORRIDOR = 1u << 8
};

enum {
  RTVLAS_COMMAND_VELOCITY = 1u << 0,
  RTVLAS_COMMAND_HEADING = 1u << 1,
  RTVLAS_COMMAND_CLIMB = 1u << 2,
  RTVLAS_COMMAND_CORRIDOR = 1u << 3
};

typedef struct RtvlasPlatformLimits {
  float max_speed_mps;
  float max_accel_mps2;
  float max_angular_rate_rad_s;
  float max_climb_rate_mps;
  float risk_flag_threshold;
  float risk_reject_threshold;
  uint32_t sensor_blackout_minimum;
} RtvlasPlatformLimits;

typedef struct RtvlasFrameInput {
  uint64_t timestamp_micros;
  uint64_t frame_id;
  uint32_t validity_mask;
  uint32_t reserved0;
  float position_ned_m[3];
  float velocity_ned_mps[3];
  float gps_position_ned_m[3];
  float gps_velocity_ned_mps[3];
  float accel_body_mps2[3];
  float gyro_body_rad_s[3];
  float optical_flow_rad_s[2];
  float airspeed_mps;
  float baro_alt_m;
  float lidar_alt_m;
  float thermal_load_w;
  float motor_power_w;
  float gps_hdop;
  uint16_t satellite_count;
  uint16_t reserved1;
  uint32_t command_validity_mask;
  float commanded_velocity_ned_mps[3];
  float commanded_heading_rad;
  float commanded_climb_rate_mps;
  float corridor_error_m;
  float corridor_half_width_m;
} RtvlasFrameInput;

typedef struct RtvlasFrameOutput {
  uint32_t status;
  uint32_t decision;
  uint32_t anomaly_mask;
  uint32_t major_violation_mask;
  float risk_score;
  float replay_score;
  float speed_mps;
  float acceleration_mps2;
  float residuals[9];
  uint8_t attestation_hmac[32];
} RtvlasFrameOutput;

typedef struct RtvlasVersionInfo {
  uint8_t build_uuid[37];
  uint8_t crypto_algorithm[16];
} RtvlasVersionInfo;

typedef struct RtvlasBuildMetadata {
  uint8_t build_timestamp[32];
  uint8_t git_hash[24];
  uint8_t performance_profile[24];
} RtvlasBuildMetadata;

typedef struct RtvlasRecoveryEstimate {
  uint32_t active;
  float position_ned_m[3];
} RtvlasRecoveryEstimate;

typedef struct RtvlasEngine RtvlasEngine;

RtvlasEngine* rtvlas_engine_create(void);
void rtvlas_engine_destroy(RtvlasEngine* engine);
RtvlasPlatformLimits rtvlas_default_limits(void);
uint32_t rtvlas_api_version(void);
RtvlasVersionInfo rtvlas_get_version_info(void);
RtvlasBuildMetadata rtvlas_get_build_metadata(void);
uint32_t rtvlas_engine_set_proof_log_path(
    RtvlasEngine* engine,
    const char* path);
uint32_t rtvlas_engine_set_trace_export_path(
    RtvlasEngine* engine,
    const char* path);
uint32_t rtvlas_engine_process(
    RtvlasEngine* engine,
    const RtvlasFrameInput* frame,
    const RtvlasPlatformLimits* limits,
    RtvlasFrameOutput* out);
uint32_t rtvlas_engine_get_session_hash(
    const RtvlasEngine* engine,
    uint8_t* out_hash,
    uintptr_t out_len);
float rtvlas_engine_get_trust_score(const RtvlasEngine* engine);
uint32_t rtvlas_engine_get_health(const RtvlasEngine* engine);
uint32_t rtvlas_get_temporal_status(const RtvlasEngine* engine);
uint32_t rtvlas_get_simulated_severity(const RtvlasEngine* engine);
RtvlasRecoveryEstimate rtvlas_get_recovery_estimate(
    const RtvlasEngine* engine);

#ifdef __cplusplus
}
#endif

#endif

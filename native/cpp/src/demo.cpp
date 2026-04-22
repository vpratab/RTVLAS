#include <cstdio>

#include "rtvlas_cpp.hpp"

int main() {
  rtvlas::Engine engine;
  RtvlasPlatformLimits limits = rtvlas_default_limits();
  limits.max_speed_mps = 40.0f;

  for (uint64_t i = 0; i < 6; ++i) {
    RtvlasFrameInput frame{};
    frame.timestamp_micros = 1'000'000 + i * 100'000;
    frame.frame_id = i + 1;
    frame.validity_mask = RTVLAS_SENSOR_GPS | RTVLAS_SENSOR_INERTIAL |
                          RTVLAS_SENSOR_AIRSPEED | RTVLAS_SENSOR_BARO |
                          RTVLAS_SENSOR_LIDAR | RTVLAS_SENSOR_THERMAL;
    frame.velocity_ned_mps[0] = (i < 3) ? 12.0f : 0.0f;
    frame.gps_velocity_ned_mps[0] = (i < 3) ? 12.1f : 8.0f;
    frame.gps_position_ned_m[0] = 100.0f + static_cast<float>(i);
    frame.accel_body_mps2[0] = (i < 3) ? 1.0f : 0.1f;
    frame.airspeed_mps = 12.0f;
    frame.baro_alt_m = 120.0f;
    frame.lidar_alt_m = 119.4f;
    frame.thermal_load_w = 160.0f;
    frame.motor_power_w = 170.0f;
    frame.gps_hdop = 0.9f;
    frame.satellite_count = 10;

    const RtvlasFrameOutput out = engine.Process(frame, limits);
    std::printf(
        "frame=%llu decision=%u risk=%.3f replay=%.3f anomalies=0x%08x violations=0x%08x\n",
        static_cast<unsigned long long>(frame.frame_id), out.decision, out.risk_score,
        out.replay_score, out.anomaly_mask, out.major_violation_mask);
  }

  return 0;
}

// SPDX-License-Identifier: Apache-2.0
//
// Copyright (c) 2025 RTVLAS contributors

#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <vector>

#include "rtvlas_native.h"

namespace {

constexpr double kEarthRadiusMeters = 6378137.0;
constexpr double kPi = 3.14159265358979323846;

struct FlightSample {
  uint64_t timestamp_us = 0;
  double lat_deg = 0.0;
  double lon_deg = 0.0;
  double alt_m = 0.0;
  double roll_rad = 0.0;
  double pitch_rad = 0.0;
  double yaw_rad = 0.0;
  double vx_mps = 0.0;
  double vy_mps = 0.0;
  double vz_mps = 0.0;
  uint32_t command_validity_mask = 0;
  double commanded_vx_mps = 0.0;
  double commanded_vy_mps = 0.0;
  double commanded_vz_mps = 0.0;
  double commanded_heading_rad = 0.0;
  double commanded_climb_rate_mps = 0.0;
  double corridor_error_m = 0.0;
  double corridor_half_width_m = 0.0;
};

struct BinaryFlightRecord {
  uint64_t timestamp_us;
  double lat_deg;
  double lon_deg;
  double alt_m;
  float roll_rad;
  float pitch_rad;
  float yaw_rad;
  float vx_mps;
  float vy_mps;
  float vz_mps;
};

struct OrientationState {
  bool initialized = false;
  uint64_t timestamp_us = 0;
  double roll_rad = 0.0;
  double pitch_rad = 0.0;
  double yaw_rad = 0.0;
};

using HeaderIndex = std::unordered_map<std::string, size_t>;

bool EndsWith(const std::string& value, const std::string& suffix) {
  return value.size() >= suffix.size() &&
         value.compare(value.size() - suffix.size(), suffix.size(), suffix) == 0;
}

std::string ToLower(std::string value) {
  std::transform(value.begin(), value.end(), value.begin(), [](unsigned char c) {
    return static_cast<char>(std::tolower(c));
  });
  return value;
}

std::string Trim(std::string value) {
  const auto first = value.find_first_not_of(" \t\r\n\"");
  if (first == std::string::npos) {
    return "";
  }
  const auto last = value.find_last_not_of(" \t\r\n\"");
  return value.substr(first, last - first + 1);
}

std::vector<std::string> SplitCsvLine(const std::string& line) {
  std::vector<std::string> fields;
  std::string current;
  bool in_quotes = false;
  for (char ch : line) {
    if (ch == '"') {
      in_quotes = !in_quotes;
      continue;
    }
    if (ch == ',' && !in_quotes) {
      fields.push_back(Trim(current));
      current.clear();
      continue;
    }
    current.push_back(ch);
  }
  fields.push_back(Trim(current));
  return fields;
}

HeaderIndex BuildHeaderIndex(const std::vector<std::string>& headers) {
  HeaderIndex index;
  for (size_t i = 0; i < headers.size(); ++i) {
    index.emplace(ToLower(Trim(headers[i])), i);
  }
  return index;
}

bool TryGetField(const std::vector<std::string>& row, const HeaderIndex& header_index,
                 std::initializer_list<const char*> keys, std::string* value) {
  for (const char* key : keys) {
    const auto it = header_index.find(ToLower(key));
    if (it != header_index.end() && it->second < row.size()) {
      *value = row[it->second];
      return true;
    }
  }
  return false;
}

bool TryParseDouble(const std::vector<std::string>& row, const HeaderIndex& header_index,
                    std::initializer_list<const char*> keys, double* out) {
  std::string value;
  if (!TryGetField(row, header_index, keys, &value) || value.empty()) {
    return false;
  }
  *out = std::stod(value);
  return true;
}

bool TryParseUint64(const std::vector<std::string>& row, const HeaderIndex& header_index,
                    std::initializer_list<const char*> keys, uint64_t* out) {
  std::string value;
  if (!TryGetField(row, header_index, keys, &value) || value.empty()) {
    return false;
  }
  *out = static_cast<uint64_t>(std::stoull(value));
  return true;
}

void AdvanceOrientation(OrientationState* orientation, uint64_t timestamp_us, double gx_rad_s,
                        double gy_rad_s, double gz_rad_s) {
  if (!orientation->initialized) {
    orientation->initialized = true;
    orientation->timestamp_us = timestamp_us;
    return;
  }
  if (timestamp_us <= orientation->timestamp_us) {
    return;
  }
  const double dt =
      static_cast<double>(timestamp_us - orientation->timestamp_us) / 1'000'000.0;
  orientation->roll_rad += gx_rad_s * dt;
  orientation->pitch_rad += gy_rad_s * dt;
  orientation->yaw_rad += gz_rad_s * dt;
  orientation->timestamp_us = timestamp_us;
}

bool ParseDirectCsvLine(const std::vector<std::string>& fields, FlightSample* sample) {
  if (fields.size() < 10) {
    return false;
  }

  sample->timestamp_us = std::stoull(fields[0]);
  sample->lat_deg = std::stod(fields[1]);
  sample->lon_deg = std::stod(fields[2]);
  sample->alt_m = std::stod(fields[3]);
  sample->roll_rad = std::stod(fields[4]);
  sample->pitch_rad = std::stod(fields[5]);
  sample->yaw_rad = std::stod(fields[6]);
  sample->vx_mps = std::stod(fields[7]);
  sample->vy_mps = std::stod(fields[8]);
  sample->vz_mps = std::stod(fields[9]);
  if (fields.size() >= 18) {
    sample->command_validity_mask = static_cast<uint32_t>(std::stoul(fields[10]));
    sample->commanded_vx_mps = std::stod(fields[11]);
    sample->commanded_vy_mps = std::stod(fields[12]);
    sample->commanded_vz_mps = std::stod(fields[13]);
    sample->commanded_heading_rad = std::stod(fields[14]);
    sample->commanded_climb_rate_mps = std::stod(fields[15]);
    sample->corridor_error_m = std::stod(fields[16]);
    sample->corridor_half_width_m = std::stod(fields[17]);
  }
  return true;
}

std::vector<FlightSample> LoadDirectCsv(const std::string& path) {
  std::ifstream in(path);
  if (!in) {
    throw std::runtime_error("failed to open CSV: " + path);
  }

  std::vector<FlightSample> samples;
  std::string line;
  bool first_line = true;
  while (std::getline(in, line)) {
    if (line.empty()) {
      continue;
    }
    if (first_line && line.find("timestamp") != std::string::npos) {
      first_line = false;
      continue;
    }
    first_line = false;
    FlightSample sample;
    if (ParseDirectCsvLine(SplitCsvLine(line), &sample)) {
      samples.push_back(sample);
    }
  }
  return samples;
}

double NormalizeDegrees(double value) {
  if (std::abs(value) > 180.0) {
    return value / 1.0e7;
  }
  return value;
}

double NormalizeAltitudeMeters(double value) {
  if (std::abs(value) > 10000.0) {
    return value / 1000.0;
  }
  return value;
}

double NormalizeVelocityMetersPerSecond(double value) {
  if (std::abs(value) > 100.0) {
    return value / 100.0;
  }
  return value;
}

double NormalizeGyroRadPerSecond(double value) {
  if (std::abs(value) > 20.0) {
    return value / 1000.0;
  }
  return value;
}

uint64_t ExtractTimestampUs(const std::vector<std::string>& row,
                            const HeaderIndex& header_index) {
  uint64_t timestamp_us = 0;
  if (TryParseUint64(row, header_index, {"timestamp_us", "time_usec", "timeus"},
                     &timestamp_us)) {
    return timestamp_us;
  }
  if (TryParseUint64(row, header_index, {"time_boot_ms", "timestamp_ms"},
                     &timestamp_us)) {
    return timestamp_us * 1000;
  }
  return 0;
}

std::vector<FlightSample> LoadMavlinkCsv(const std::string& path) {
  std::ifstream in(path);
  if (!in) {
    throw std::runtime_error("failed to open MAVLink CSV: " + path);
  }

  std::string header_line;
  if (!std::getline(in, header_line)) {
    return {};
  }
  const std::vector<std::string> headers = SplitCsvLine(header_line);
  const HeaderIndex header_index = BuildHeaderIndex(headers);
  OrientationState orientation{};
  std::vector<FlightSample> samples;
  std::string line;
  while (std::getline(in, line)) {
    if (line.empty()) {
      continue;
    }
    const std::vector<std::string> row = SplitCsvLine(line);
    std::string message_type;
    if (!TryGetField(row, header_index,
                     {"message_type", "mavpackettype", "msg_name", "type"},
                     &message_type)) {
      continue;
    }
    message_type = ToLower(message_type);
    if (message_type == "raw_imu") {
      const uint64_t timestamp_us = ExtractTimestampUs(row, header_index);
      double xgyro = 0.0;
      double ygyro = 0.0;
      double zgyro = 0.0;
      TryParseDouble(row, header_index, {"xgyro", "gyro_x", "gyrx"}, &xgyro);
      TryParseDouble(row, header_index, {"ygyro", "gyro_y", "gyry"}, &ygyro);
      TryParseDouble(row, header_index, {"zgyro", "gyro_z", "gyrz"}, &zgyro);
      AdvanceOrientation(&orientation, timestamp_us, NormalizeGyroRadPerSecond(xgyro),
                         NormalizeGyroRadPerSecond(ygyro),
                         NormalizeGyroRadPerSecond(zgyro));
      continue;
    }
    if (message_type != "global_position_int") {
      continue;
    }

    FlightSample sample;
    sample.timestamp_us = ExtractTimestampUs(row, header_index);
    double lat = 0.0;
    double lon = 0.0;
    double alt = 0.0;
    double vx = 0.0;
    double vy = 0.0;
    double vz = 0.0;
    if (!TryParseDouble(row, header_index, {"lat", "latitude"}, &lat) ||
        !TryParseDouble(row, header_index, {"lon", "longitude", "lng"}, &lon) ||
        !TryParseDouble(row, header_index, {"alt", "altitude"}, &alt)) {
      continue;
    }
    TryParseDouble(row, header_index, {"vx", "vel_x"}, &vx);
    TryParseDouble(row, header_index, {"vy", "vel_y"}, &vy);
    TryParseDouble(row, header_index, {"vz", "vel_z"}, &vz);

    sample.lat_deg = NormalizeDegrees(lat);
    sample.lon_deg = NormalizeDegrees(lon);
    sample.alt_m = NormalizeAltitudeMeters(alt);
    sample.roll_rad = orientation.roll_rad;
    sample.pitch_rad = orientation.pitch_rad;
    sample.yaw_rad = orientation.yaw_rad;
    sample.vx_mps = NormalizeVelocityMetersPerSecond(vx);
    sample.vy_mps = NormalizeVelocityMetersPerSecond(vy);
    sample.vz_mps = NormalizeVelocityMetersPerSecond(vz);
    samples.push_back(sample);
  }
  return samples;
}

uint16_t ReadU16Le(const uint8_t* ptr) {
  return static_cast<uint16_t>(ptr[0]) |
         (static_cast<uint16_t>(ptr[1]) << 8);
}

int16_t ReadI16Le(const uint8_t* ptr) {
  return static_cast<int16_t>(ReadU16Le(ptr));
}

uint32_t ReadU32Le(const uint8_t* ptr) {
  return static_cast<uint32_t>(ptr[0]) |
         (static_cast<uint32_t>(ptr[1]) << 8) |
         (static_cast<uint32_t>(ptr[2]) << 16) |
         (static_cast<uint32_t>(ptr[3]) << 24);
}

int32_t ReadI32Le(const uint8_t* ptr) {
  return static_cast<int32_t>(ReadU32Le(ptr));
}

uint64_t ReadU64Le(const uint8_t* ptr) {
  uint64_t value = 0;
  for (size_t i = 0; i < 8; ++i) {
    value |= static_cast<uint64_t>(ptr[i]) << (i * 8);
  }
  return value;
}

void ParseMavlinkPayload(uint32_t msg_id, const uint8_t* payload, size_t payload_len,
                         OrientationState* orientation,
                         std::vector<FlightSample>* samples) {
  if (msg_id == 27 && payload_len >= 26) {
    const uint64_t timestamp_us = ReadU64Le(payload);
    const double xgyro = NormalizeGyroRadPerSecond(ReadI16Le(payload + 14));
    const double ygyro = NormalizeGyroRadPerSecond(ReadI16Le(payload + 16));
    const double zgyro = NormalizeGyroRadPerSecond(ReadI16Le(payload + 18));
    AdvanceOrientation(orientation, timestamp_us, xgyro, ygyro, zgyro);
    return;
  }
  if (msg_id != 33 || payload_len < 28) {
    return;
  }

  FlightSample sample;
  sample.timestamp_us = static_cast<uint64_t>(ReadU32Le(payload)) * 1000;
  sample.lat_deg = NormalizeDegrees(ReadI32Le(payload + 4));
  sample.lon_deg = NormalizeDegrees(ReadI32Le(payload + 8));
  sample.alt_m = NormalizeAltitudeMeters(ReadI32Le(payload + 12));
  sample.roll_rad = orientation->roll_rad;
  sample.pitch_rad = orientation->pitch_rad;
  sample.yaw_rad = orientation->yaw_rad;
  sample.vx_mps = NormalizeVelocityMetersPerSecond(ReadI16Le(payload + 20));
  sample.vy_mps = NormalizeVelocityMetersPerSecond(ReadI16Le(payload + 22));
  sample.vz_mps = NormalizeVelocityMetersPerSecond(ReadI16Le(payload + 24));
  samples->push_back(sample);
}

std::vector<FlightSample> LoadTlog(const std::string& path) {
  std::ifstream in(path, std::ios::binary);
  if (!in) {
    throw std::runtime_error("failed to open MAVLink log: " + path);
  }
  const std::vector<uint8_t> data((std::istreambuf_iterator<char>(in)),
                                  std::istreambuf_iterator<char>());

  OrientationState orientation{};
  std::vector<FlightSample> samples;
  size_t pos = 0;
  while (pos < data.size()) {
    const uint8_t stx = data[pos];
    if (stx == 0xFD) {
      if (pos + 10 > data.size()) {
        break;
      }
      const uint8_t payload_len = data[pos + 1];
      const uint8_t incompat_flags = data[pos + 2];
      const size_t signature_len = (incompat_flags & 0x01) != 0 ? 13u : 0u;
      const size_t frame_len = 10u + payload_len + 2u + signature_len;
      if (pos + frame_len > data.size()) {
        break;
      }
      const uint32_t msg_id = static_cast<uint32_t>(data[pos + 7]) |
                              (static_cast<uint32_t>(data[pos + 8]) << 8) |
                              (static_cast<uint32_t>(data[pos + 9]) << 16);
      ParseMavlinkPayload(msg_id, data.data() + pos + 10, payload_len, &orientation,
                          &samples);
      pos += frame_len;
      continue;
    }
    if (stx == 0xFE) {
      if (pos + 6 > data.size()) {
        break;
      }
      const uint8_t payload_len = data[pos + 1];
      const size_t frame_len = 6u + payload_len + 2u;
      if (pos + frame_len > data.size()) {
        break;
      }
      const uint32_t msg_id = data[pos + 5];
      ParseMavlinkPayload(msg_id, data.data() + pos + 6, payload_len, &orientation,
                          &samples);
      pos += frame_len;
      continue;
    }
    ++pos;
  }
  return samples;
}

std::vector<FlightSample> LoadBinary(const std::string& path) {
  std::ifstream in(path, std::ios::binary);
  if (!in) {
    throw std::runtime_error("failed to open binary log: " + path);
  }

  std::vector<FlightSample> samples;
  BinaryFlightRecord record{};
  while (in.read(reinterpret_cast<char*>(&record), sizeof(record))) {
    FlightSample sample;
    sample.timestamp_us = record.timestamp_us;
    sample.lat_deg = record.lat_deg;
    sample.lon_deg = record.lon_deg;
    sample.alt_m = record.alt_m;
    sample.roll_rad = record.roll_rad;
    sample.pitch_rad = record.pitch_rad;
    sample.yaw_rad = record.yaw_rad;
    sample.vx_mps = record.vx_mps;
    sample.vy_mps = record.vy_mps;
    sample.vz_mps = record.vz_mps;
    samples.push_back(sample);
  }
  return samples;
}

std::vector<FlightSample> LoadCsv(const std::string& path) {
  std::ifstream in(path);
  if (!in) {
    throw std::runtime_error("failed to open CSV: " + path);
  }
  std::string header_line;
  if (!std::getline(in, header_line)) {
    return {};
  }
  const std::string lower_header = ToLower(header_line);
  if (lower_header.find("message_type") != std::string::npos ||
      lower_header.find("mavpackettype") != std::string::npos ||
      lower_header.find("global_position_int") != std::string::npos) {
    return LoadMavlinkCsv(path);
  }
  return LoadDirectCsv(path);
}

std::vector<FlightSample> LoadFlightLog(const std::string& path) {
  if (EndsWith(path, ".bin")) {
    return LoadBinary(path);
  }
  if (EndsWith(path, ".tlog")) {
    return LoadTlog(path);
  }
  return LoadCsv(path);
}

std::array<float, 3> GpsToLocalNed(const FlightSample& sample,
                                   const FlightSample& origin) {
  const double lat0_rad = origin.lat_deg * kPi / 180.0;
  const double lat_rad = sample.lat_deg * kPi / 180.0;
  const double lon_rad = sample.lon_deg * kPi / 180.0;
  const double lon0_rad = origin.lon_deg * kPi / 180.0;
  const double north = (lat_rad - lat0_rad) * kEarthRadiusMeters;
  const double east = (lon_rad - lon0_rad) * kEarthRadiusMeters * std::cos(lat0_rad);
  const double down = -(sample.alt_m - origin.alt_m);
  return {static_cast<float>(north), static_cast<float>(east),
          static_cast<float>(down)};
}

std::array<float, 3> IntegrateInertialPosition(
    const std::array<float, 3>& previous_position, const FlightSample& previous,
    const FlightSample& current) {
  const double dt =
      static_cast<double>(current.timestamp_us - previous.timestamp_us) / 1e6;
  return {
      previous_position[0] + static_cast<float>(current.vx_mps * dt),
      previous_position[1] + static_cast<float>(current.vy_mps * dt),
      previous_position[2] + static_cast<float>(-current.vz_mps * dt),
  };
}

std::array<float, 3> ComputeGpsVelocity(
    const std::array<float, 3>& previous_position,
    const std::array<float, 3>& current_position, uint64_t previous_ts,
    uint64_t current_ts) {
  const double dt = static_cast<double>(current_ts - previous_ts) / 1e6;
  if (dt <= 0.0) {
    return {0.0f, 0.0f, 0.0f};
  }
  return {
      static_cast<float>((current_position[0] - previous_position[0]) / dt),
      static_cast<float>((current_position[1] - previous_position[1]) / dt),
      static_cast<float>((current_position[2] - previous_position[2]) / dt),
  };
}

bool IsGpsActive(const FlightSample& sample) {
  return !(std::abs(sample.lat_deg) < 1e-6 && std::abs(sample.lon_deg) < 1e-6 &&
           std::abs(sample.alt_m) < 1e-3);
}

void PrintUsage() {
  std::cerr
      << "usage: rtvlas_validator <flight_log.csv|flight_log.bin|flight_log.tlog> "
         "[proof_log.bin] [--trace [flight_trace.json]]\n";
}

}  // namespace

int main(int argc, char** argv) {
  if (argc < 2) {
    PrintUsage();
    return 1;
  }

  const std::string input_path = argv[1];
  std::string proof_log_path = "rtvlas_proof_integrity.bin";
  std::string trace_path;
  for (int i = 2; i < argc; ++i) {
    const std::string arg = argv[i];
    if (arg == "--trace") {
      if (i + 1 < argc && std::string(argv[i + 1]).rfind("--", 0) != 0) {
        trace_path = argv[++i];
      } else {
        trace_path = "flight_trace.json";
      }
    } else if (proof_log_path == "rtvlas_proof_integrity.bin") {
      proof_log_path = arg;
    }
  }
  const std::string lower_input = ToLower(input_path);
  const bool attack_mode = lower_input.find("spoof") != std::string::npos ||
                           lower_input.find("intermittent") != std::string::npos ||
                           lower_input.find("jammed") != std::string::npos ||
                           lower_input.find("stealth") != std::string::npos ||
                           lower_input.find("time_shift") != std::string::npos;

  try {
    const std::vector<FlightSample> samples = LoadFlightLog(input_path);
    if (samples.size() < 2) {
      throw std::runtime_error("need at least two flight samples");
    }

    auto origin_it = std::find_if(samples.begin(), samples.end(), IsGpsActive);
    if (origin_it == samples.end()) {
      throw std::runtime_error("no valid GPS fix found in input log");
    }

    RtvlasPlatformLimits limits = rtvlas_default_limits();
    limits.max_speed_mps = 40.0f;
    limits.max_accel_mps2 = 20.0f;
    const RtvlasVersionInfo version_info = rtvlas_get_version_info();
    const RtvlasBuildMetadata build_metadata = rtvlas_get_build_metadata();

    RtvlasEngine* raw = rtvlas_engine_create();
    if (raw == nullptr) {
      throw std::runtime_error("failed to create RTVLAS engine");
    }
    if (rtvlas_engine_set_proof_log_path(raw, proof_log_path.c_str()) !=
        RTVLAS_STATUS_OK) {
      rtvlas_engine_destroy(raw);
      throw std::runtime_error("failed to configure proof log path");
    }
    if (!trace_path.empty() &&
        rtvlas_engine_set_trace_export_path(raw, trace_path.c_str()) !=
            RTVLAS_STATUS_OK) {
      rtvlas_engine_destroy(raw);
      throw std::runtime_error("failed to configure trace export path");
    }

    const FlightSample& origin = *origin_it;
    std::array<float, 3> inertial_position = {0.0f, 0.0f, 0.0f};
    std::array<float, 3> previous_gps_position = {0.0f, 0.0f, 0.0f};
    uint64_t previous_gps_ts = 0;
    bool has_previous_gps = false;

    uint32_t flagged_frames = 0;
    for (size_t i = 0; i < samples.size(); ++i) {
      const FlightSample& sample = samples[i];
      const FlightSample& previous = samples[i == 0 ? 0 : i - 1];
      if (i > 0) {
        inertial_position = IntegrateInertialPosition(inertial_position, previous, sample);
      }

      const bool gps_active = IsGpsActive(sample);
      std::array<float, 3> gps_position = {0.0f, 0.0f, 0.0f};
      std::array<float, 3> gps_velocity = {0.0f, 0.0f, 0.0f};
      if (gps_active) {
        gps_position = GpsToLocalNed(sample, origin);
        if (has_previous_gps) {
          gps_velocity = ComputeGpsVelocity(previous_gps_position, gps_position,
                                            previous_gps_ts, sample.timestamp_us);
        }
        previous_gps_position = gps_position;
        previous_gps_ts = sample.timestamp_us;
        has_previous_gps = true;
      }

      RtvlasFrameInput frame{};
      frame.timestamp_micros = sample.timestamp_us;
      frame.frame_id = static_cast<uint64_t>(i + 1);
      frame.validity_mask = RTVLAS_SENSOR_INERTIAL | RTVLAS_SENSOR_AIRSPEED |
                            RTVLAS_SENSOR_BARO | RTVLAS_SENSOR_LIDAR |
                            RTVLAS_SENSOR_THERMAL;
      if (gps_active) {
        frame.validity_mask |= RTVLAS_SENSOR_GPS;
      }
      std::memcpy(frame.position_ned_m, inertial_position.data(),
                  sizeof(frame.position_ned_m));
      frame.velocity_ned_mps[0] = static_cast<float>(sample.vx_mps);
      frame.velocity_ned_mps[1] = static_cast<float>(sample.vy_mps);
      frame.velocity_ned_mps[2] = static_cast<float>(sample.vz_mps);
      std::memcpy(frame.gps_position_ned_m, gps_position.data(),
                  sizeof(frame.gps_position_ned_m));
      std::memcpy(frame.gps_velocity_ned_mps, gps_velocity.data(),
                  sizeof(frame.gps_velocity_ned_mps));
      const double dt = i == 0
                            ? 0.1
                            : static_cast<double>(sample.timestamp_us -
                                                   previous.timestamp_us) /
                                  1e6;
      frame.accel_body_mps2[0] =
          i == 0 ? 0.0f
                 : static_cast<float>((sample.vx_mps - previous.vx_mps) / dt);
      frame.accel_body_mps2[1] =
          i == 0 ? 0.0f
                 : static_cast<float>((sample.vy_mps - previous.vy_mps) / dt);
      frame.accel_body_mps2[2] =
          i == 0 ? 0.0f
                 : static_cast<float>((sample.vz_mps - previous.vz_mps) / dt);
      frame.gyro_body_rad_s[0] = static_cast<float>(
          (sample.roll_rad - previous.roll_rad) / (dt > 0.0 ? dt : 0.1));
      frame.gyro_body_rad_s[1] = static_cast<float>(
          (sample.pitch_rad - previous.pitch_rad) / (dt > 0.0 ? dt : 0.1));
      frame.gyro_body_rad_s[2] = static_cast<float>(
          (sample.yaw_rad - previous.yaw_rad) / (dt > 0.0 ? dt : 0.1));
      frame.airspeed_mps = static_cast<float>(
          std::sqrt(sample.vx_mps * sample.vx_mps + sample.vy_mps * sample.vy_mps));
      frame.baro_alt_m = static_cast<float>(sample.alt_m);
      frame.lidar_alt_m = static_cast<float>(sample.alt_m - 0.2);
      frame.thermal_load_w = 155.0f;
      frame.motor_power_w = 165.0f;
      frame.gps_hdop = gps_active ? (attack_mode ? 1.8f : 0.9f) : 99.0f;
      frame.satellite_count = gps_active ? static_cast<uint16_t>(attack_mode ? 8 : 11) : 0;
      frame.command_validity_mask = sample.command_validity_mask;
      frame.commanded_velocity_ned_mps[0] =
          static_cast<float>(sample.commanded_vx_mps);
      frame.commanded_velocity_ned_mps[1] =
          static_cast<float>(sample.commanded_vy_mps);
      frame.commanded_velocity_ned_mps[2] =
          static_cast<float>(sample.commanded_vz_mps);
      frame.commanded_heading_rad =
          static_cast<float>(sample.commanded_heading_rad);
      frame.commanded_climb_rate_mps =
          static_cast<float>(sample.commanded_climb_rate_mps);
      frame.corridor_error_m = static_cast<float>(sample.corridor_error_m);
      frame.corridor_half_width_m =
          static_cast<float>(sample.corridor_half_width_m);

      RtvlasFrameOutput out{};
      if (rtvlas_engine_process(raw, &frame, &limits, &out) != RTVLAS_STATUS_OK) {
        rtvlas_engine_destroy(raw);
        throw std::runtime_error("rtvlas_engine_process failed");
      }

      const RtvlasRecoveryEstimate recovery = rtvlas_get_recovery_estimate(raw);
      const uint32_t severity = rtvlas_get_simulated_severity(raw);
      const uint32_t temporal_status = rtvlas_get_temporal_status(raw);
      if (out.decision == RTVLAS_DECISION_REJECT ||
          out.decision == RTVLAS_DECISION_BLACKOUT) {
        ++flagged_frames;
      }

      std::cout << "frame=" << frame.frame_id << " decision=" << out.decision
                << " trust=" << std::fixed << std::setprecision(3)
                << rtvlas_engine_get_trust_score(raw) << " risk=" << out.risk_score
                << " replay=" << out.replay_score << " severity=" << severity
                << " temporal=" << temporal_status
                << " recovery_active=" << recovery.active
                << " residual0=" << out.residuals[0]
                << " cmd_track=" << out.residuals[6]
                << " cmd_env=" << out.residuals[7]
                << " corridor=" << out.residuals[8] << '\n';
    }

    uint8_t session_hash[32] = {};
    if (rtvlas_engine_get_session_hash(raw, session_hash, sizeof(session_hash)) !=
        RTVLAS_STATUS_OK) {
      rtvlas_engine_destroy(raw);
      throw std::runtime_error("failed to retrieve session hash");
    }

    std::cout << "flagged_frames=" << flagged_frames << '\n';
    std::cout << "build_uuid=" << reinterpret_cast<const char*>(version_info.build_uuid)
              << '\n';
    std::cout << "algorithm="
              << reinterpret_cast<const char*>(version_info.crypto_algorithm)
              << '\n';
    std::cout << "build_timestamp="
              << reinterpret_cast<const char*>(build_metadata.build_timestamp)
              << '\n';
    std::cout << "git_hash="
              << reinterpret_cast<const char*>(build_metadata.git_hash) << '\n';
    std::cout << "performance_profile="
              << reinterpret_cast<const char*>(build_metadata.performance_profile)
              << '\n';
    std::cout << "health_mask=" << rtvlas_engine_get_health(raw) << '\n';
    std::cout << "temporal_status=" << rtvlas_get_temporal_status(raw) << '\n';
    std::cout << "simulated_severity=" << rtvlas_get_simulated_severity(raw) << '\n';
    const RtvlasRecoveryEstimate final_recovery = rtvlas_get_recovery_estimate(raw);
    std::cout << "recovery_active=" << final_recovery.active << '\n';
    std::cout << "recovery_estimate_ned=" << std::fixed << std::setprecision(3)
              << final_recovery.position_ned_m[0] << ","
              << final_recovery.position_ned_m[1] << ","
              << final_recovery.position_ned_m[2] << '\n';
    std::cout << "session_hash=";
    for (uint8_t byte : session_hash) {
      std::cout << std::hex << std::setw(2) << std::setfill('0')
                << static_cast<unsigned>(byte);
    }
    std::cout << std::dec << '\n';
    std::cout << "proof_log=" << proof_log_path << '\n';
    if (!trace_path.empty()) {
      std::cout << "trace_log=" << trace_path << '\n';
    }

    rtvlas_engine_destroy(raw);
    return 0;
  } catch (const std::exception& ex) {
    std::cerr << "validator error: " << ex.what() << '\n';
    return 1;
  }
}

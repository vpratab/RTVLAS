// SPDX-License-Identifier: Apache-2.0
//
// Copyright (c) 2025 RTVLAS contributors

use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use rtvlas_native::{
    RTVLAS_DECISION_BLACKOUT, RTVLAS_DECISION_REJECT, RTVLAS_SENSOR_AIRSPEED,
    RTVLAS_SENSOR_BARO, RTVLAS_SENSOR_GPS, RTVLAS_SENSOR_INERTIAL, RTVLAS_SENSOR_LIDAR,
    RTVLAS_SENSOR_THERMAL, RtvlasEngine, RtvlasFrameInput, RtvlasPlatformLimits,
};

const EARTH_RADIUS_M: f64 = 6_378_137.0;
const MAVLINK_V1_STX: u8 = 0xFE;
const MAVLINK_V2_STX: u8 = 0xFD;
const MAVLINK_MSG_ID_RAW_IMU: u32 = 27;
const MAVLINK_MSG_ID_ATTITUDE: u32 = 30;
const MAVLINK_MSG_ID_GLOBAL_POSITION_INT: u32 = 33;
const MAVLINK_MSG_ID_HIGHRES_IMU: u32 = 105;
const BINARY_FLIGHT_RECORD_LEN: usize = 56;
const MAVLINK_CRC_EXTRA_RAW_IMU: u8 = 144;
const MAVLINK_CRC_EXTRA_ATTITUDE: u8 = 39;
const MAVLINK_CRC_EXTRA_GLOBAL_POSITION_INT: u8 = 104;
const MAVLINK_CRC_EXTRA_HIGHRES_IMU: u8 = 93;

#[derive(Clone, Copy, Debug, Default)]
struct FlightSample {
    timestamp_us: u64,
    lat_deg: f64,
    lon_deg: f64,
    alt_m: f64,
    roll_rad: f64,
    pitch_rad: f64,
    yaw_rad: f64,
    vx_mps: f64,
    vy_mps: f64,
    vz_mps: f64,
    command_validity_mask: u32,
    commanded_vx_mps: f64,
    commanded_vy_mps: f64,
    commanded_vz_mps: f64,
    commanded_heading_rad: f64,
    commanded_climb_rate_mps: f64,
    corridor_error_m: f64,
    corridor_half_width_m: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct OrientationState {
    initialized: bool,
    timestamp_us: u64,
    roll_rad: f64,
    pitch_rad: f64,
    yaw_rad: f64,
}

#[derive(Debug)]
struct Config {
    input_path: Option<PathBuf>,
    udp_listen: Option<String>,
    serial_port: Option<String>,
    proof_log: Option<PathBuf>,
    trace_path: Option<PathBuf>,
    no_sleep: bool,
    max_frames: Option<usize>,
    live_timeout_ms: u64,
    baud_rate: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            input_path: None,
            udp_listen: None,
            serial_port: None,
            proof_log: None,
            trace_path: None,
            no_sleep: false,
            max_frames: None,
            live_timeout_ms: 250,
            baud_rate: 115_200,
        }
    }
}

#[derive(Default)]
struct MavlinkDecoder {
    buffer: Vec<u8>,
    orientation: OrientationState,
}

struct ShadowRuntime {
    engine: RtvlasEngine,
    limits: RtvlasPlatformLimits,
    origin: Option<FlightSample>,
    previous_sample: Option<FlightSample>,
    inertial_position: [f32; 3],
    previous_gps_position: [f32; 3],
    previous_gps_timestamp: u64,
    has_previous_gps: bool,
    reject_frames: u64,
    first_reject: Option<u64>,
    frame_count: u64,
}

type HeaderIndex = HashMap<String, usize>;

fn main() {
    if let Err(error) = run() {
        eprintln!("rtvlas_agent error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let config = parse_args(env::args().skip(1))?;
    let configured_sources = usize::from(config.input_path.is_some())
        + usize::from(config.udp_listen.is_some())
        + usize::from(config.serial_port.is_some());
    if configured_sources != 1 {
        return Err(
            "provide exactly one of --input-log/--input-csv, --udp-listen, or --serial".into(),
        );
    }

    if let Some(path) = config.input_path.as_ref() {
        run_file_replay(&config, path)
    } else if let Some(listen_addr) = config.udp_listen.as_ref() {
        run_udp_shadow_mode(&config, listen_addr)
    } else if let Some(serial_port) = config.serial_port.as_ref() {
        run_serial_shadow_mode(&config, serial_port)
    } else {
        Err("no input source configured".into())
    }
}

fn run_file_replay(config: &Config, input_path: &Path) -> Result<(), Box<dyn Error>> {
    let samples = load_flight_samples(input_path)?;
    if samples.len() < 2 {
        return Err("need at least two flight samples".into());
    }

    let mut runtime = ShadowRuntime::new(config)?;
    for (index, sample) in samples.iter().enumerate() {
        runtime.process_sample(*sample)?;

        if !config.no_sleep {
            let next = samples.get(index + 1).copied();
            if let Some(next_sample) = next {
                let delta_us = next_sample
                    .timestamp_us
                    .saturating_sub(sample.timestamp_us)
                    .min(250_000);
                if delta_us > 0 {
                    thread::sleep(Duration::from_micros(delta_us));
                }
            }
        }
    }

    runtime.print_summary(&input_path.display().to_string());
    Ok(())
}

fn run_udp_shadow_mode(config: &Config, listen_addr: &str) -> Result<(), Box<dyn Error>> {
    let socket = UdpSocket::bind(listen_addr)?;
    socket.set_read_timeout(Some(Duration::from_millis(config.live_timeout_ms)))?;
    println!("udp_listening={listen_addr}");

    let mut runtime = ShadowRuntime::new(config)?;
    let mut decoder = MavlinkDecoder::default();
    let mut datagram = [0u8; 4096];

    'listen: loop {
        if let Some(max_frames) = config.max_frames {
            if runtime.frame_count() as usize >= max_frames {
                break;
            }
        }

        match socket.recv(&mut datagram) {
            Ok(length) => {
                let samples = decoder.push_bytes(&datagram[..length]);
                for sample in samples {
                    runtime.process_sample(sample)?;
                    if let Some(max_frames) = config.max_frames {
                        if runtime.frame_count() as usize >= max_frames {
                            break 'listen;
                        }
                    }
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(error) => return Err(error.into()),
        }
    }

    runtime.print_summary(&format!("udp://{listen_addr}"));
    Ok(())
}

fn run_serial_shadow_mode(config: &Config, serial_port: &str) -> Result<(), Box<dyn Error>> {
    let mut port = serialport::new(serial_port, config.baud_rate)
        .timeout(Duration::from_millis(config.live_timeout_ms))
        .open()?;
    println!("serial_listening={serial_port}");
    println!("serial_baud_rate={}", config.baud_rate);

    let mut runtime = ShadowRuntime::new(config)?;
    let mut decoder = MavlinkDecoder::default();
    let mut chunk = [0u8; 1024];

    'listen: loop {
        if let Some(max_frames) = config.max_frames {
            if runtime.frame_count() as usize >= max_frames {
                break;
            }
        }

        match port.read(&mut chunk) {
            Ok(length) if length > 0 => {
                let samples = decoder.push_bytes(&chunk[..length]);
                for sample in samples {
                    runtime.process_sample(sample)?;
                    if let Some(max_frames) = config.max_frames {
                        if runtime.frame_count() as usize >= max_frames {
                            break 'listen;
                        }
                    }
                }
            }
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(error) => return Err(error.into()),
        }
    }

    runtime.print_summary(&format!("serial://{serial_port}"));
    Ok(())
}

impl MavlinkDecoder {
    fn push_bytes(&mut self, bytes: &[u8]) -> Vec<FlightSample> {
        self.buffer.extend_from_slice(bytes);
        drain_mavlink_frames(&mut self.buffer, &mut self.orientation)
    }
}

impl ShadowRuntime {
    fn new(config: &Config) -> Result<Self, Box<dyn Error>> {
        let mut engine = RtvlasEngine::new();
        if let Some(path) = config.proof_log.as_ref() {
            engine.set_proof_log_path(path)?;
        }
        if let Some(path) = config.trace_path.as_ref() {
            engine.set_trace_export_path(path)?;
        }

        let mut limits = RtvlasPlatformLimits::default();
        limits.max_speed_mps = 40.0;
        limits.max_accel_mps2 = 20.0;

        Ok(Self {
            engine,
            limits,
            origin: None,
            previous_sample: None,
            inertial_position: [0.0; 3],
            previous_gps_position: [0.0; 3],
            previous_gps_timestamp: 0,
            has_previous_gps: false,
            reject_frames: 0,
            first_reject: None,
            frame_count: 0,
        })
    }

    fn process_sample(&mut self, sample: FlightSample) -> Result<(), Box<dyn Error>> {
        let previous = self.previous_sample.unwrap_or(sample);
        if self.frame_count > 0 {
            self.inertial_position =
                integrate_inertial_position(self.inertial_position, previous, sample);
        }

        let gps_active = is_gps_active(&sample);
        if self.origin.is_none() && gps_active {
            self.origin = Some(sample);
        }

        let mut gps_position = [0.0f32; 3];
        let mut gps_velocity = [0.0f32; 3];
        if gps_active {
            let origin = self.origin.unwrap_or(sample);
            gps_position = gps_to_local_ned(sample, origin);
            if self.has_previous_gps {
                gps_velocity = compute_gps_velocity(
                    self.previous_gps_position,
                    gps_position,
                    self.previous_gps_timestamp,
                    sample.timestamp_us,
                );
            }
            self.previous_gps_position = gps_position;
            self.previous_gps_timestamp = sample.timestamp_us;
            self.has_previous_gps = true;
        }

        let dt = if self.frame_count == 0 {
            0.1
        } else {
            timestamp_delta_seconds(previous.timestamp_us, sample.timestamp_us)
        };
        let accel = if self.frame_count == 0 || dt <= 0.0 {
            [0.0f32; 3]
        } else {
            [
                ((sample.vx_mps - previous.vx_mps) / dt as f64) as f32,
                ((sample.vy_mps - previous.vy_mps) / dt as f64) as f32,
                ((sample.vz_mps - previous.vz_mps) / dt as f64) as f32,
            ]
        };
        let gyro_dt = if dt > 0.0 { dt } else { 0.1 };
        let gyro = [
            ((sample.roll_rad - previous.roll_rad) / gyro_dt as f64) as f32,
            ((sample.pitch_rad - previous.pitch_rad) / gyro_dt as f64) as f32,
            ((sample.yaw_rad - previous.yaw_rad) / gyro_dt as f64) as f32,
        ];
        let horizontal_speed = (sample.vx_mps * sample.vx_mps + sample.vy_mps * sample.vy_mps)
            .sqrt();

        let mut frame = RtvlasFrameInput {
            timestamp_micros: sample.timestamp_us,
            frame_id: self.frame_count + 1,
            validity_mask: RTVLAS_SENSOR_INERTIAL
                | RTVLAS_SENSOR_AIRSPEED
                | RTVLAS_SENSOR_BARO
                | RTVLAS_SENSOR_LIDAR
                | RTVLAS_SENSOR_THERMAL,
            position_ned_m: self.inertial_position,
            velocity_ned_mps: [sample.vx_mps as f32, sample.vy_mps as f32, sample.vz_mps as f32],
            gps_position_ned_m: gps_position,
            gps_velocity_ned_mps: gps_velocity,
            accel_body_mps2: accel,
            gyro_body_rad_s: gyro,
            airspeed_mps: horizontal_speed as f32,
            baro_alt_m: sample.alt_m as f32,
            lidar_alt_m: (sample.alt_m - 0.2) as f32,
            thermal_load_w: 155.0,
            motor_power_w: 165.0,
            gps_hdop: if gps_active { 0.9 } else { 99.0 },
            satellite_count: if gps_active { 11 } else { 0 },
            command_validity_mask: sample.command_validity_mask,
            commanded_velocity_ned_mps: [
                sample.commanded_vx_mps as f32,
                sample.commanded_vy_mps as f32,
                sample.commanded_vz_mps as f32,
            ],
            commanded_heading_rad: sample.commanded_heading_rad as f32,
            commanded_climb_rate_mps: sample.commanded_climb_rate_mps as f32,
            corridor_error_m: sample.corridor_error_m as f32,
            corridor_half_width_m: sample.corridor_half_width_m as f32,
            ..RtvlasFrameInput::default()
        };
        if gps_active {
            frame.validity_mask |= RTVLAS_SENSOR_GPS;
        }

        let output = self.engine.process(&frame, &self.limits);
        let trace = self.engine.last_trace();
        if matches!(output.decision, RTVLAS_DECISION_REJECT | RTVLAS_DECISION_BLACKOUT) {
            self.reject_frames += 1;
            self.first_reject.get_or_insert(frame.frame_id);
        }

        println!(
            "frame={} decision={} trust={:.3} risk={:.3} residual_peak={:.3} window_var={:.4} temporal={} health={} recovery_active={} cmd_track={:.3} cmd_env={:.3} corridor={:.3}",
            frame.frame_id,
            output.decision,
            trace.trust_score,
            output.risk_score,
            trace.residual_peak,
            trace.window_variance,
            trace.temporal_status,
            trace.health_mask,
            u32::from(trace.recovery_active),
            trace.command_track_error,
            trace.command_envelope_score,
            trace.corridor_excess_m,
        );

        self.previous_sample = Some(sample);
        self.frame_count += 1;
        Ok(())
    }

    fn frame_count(&self) -> u64 {
        self.frame_count
    }

    fn print_summary(&self, label: &str) {
        println!("summary.input={label}");
        println!("summary.frames={}", self.frame_count);
        println!("summary.reject_frames={}", self.reject_frames);
        println!(
            "summary.first_reject_frame={}",
            self.first_reject
                .map(|frame_id| frame_id.to_string())
                .unwrap_or_else(|| "none".to_string())
        );
        println!("summary.final_trust={:.3}", self.engine.current_trust_score());
        println!("summary.final_health={}", self.engine.health_mask());
        println!(
            "summary.final_temporal_status={}",
            self.engine.temporal_status()
        );

        let session_hash = self.engine.session_hash();
        print!("summary.session_hash=");
        for byte in session_hash {
            print!("{byte:02x}");
        }
        println!();
    }
}

fn parse_args<I>(args: I) -> Result<Config, Box<dyn Error>>
where
    I: IntoIterator<Item = String>,
{
    let mut config = Config::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--input-log" | "--input-csv" => {
                let value = args.next().ok_or("missing value after input path flag")?;
                config.input_path = Some(PathBuf::from(value));
            }
            "--udp-listen" => {
                let value = args.next().ok_or("missing value after --udp-listen")?;
                config.udp_listen = Some(value);
            }
            "--serial" => {
                let value = args.next().ok_or("missing value after --serial")?;
                config.serial_port = Some(value);
            }
            "--proof-log" => {
                let value = args.next().ok_or("missing value after --proof-log")?;
                config.proof_log = Some(PathBuf::from(value));
            }
            "--trace" => {
                let value = args.next().ok_or("missing value after --trace")?;
                config.trace_path = Some(PathBuf::from(value));
            }
            "--max-frames" | "--udp-max-frames" => {
                let value = args.next().ok_or("missing value after --max-frames")?;
                config.max_frames = Some(value.parse()?);
            }
            "--udp-timeout-ms" | "--live-timeout-ms" => {
                let value = args.next().ok_or("missing value after --live-timeout-ms")?;
                config.live_timeout_ms = value.parse()?;
            }
            "--baud-rate" => {
                let value = args.next().ok_or("missing value after --baud-rate")?;
                config.baud_rate = value.parse()?;
            }
            "--no-sleep" => {
                config.no_sleep = true;
            }
            "--help" | "-h" => {
                print_usage();
                std::process::exit(0);
            }
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    Ok(config)
}

fn print_usage() {
    eprintln!(
        "usage: rtvlas_agent (--input-log <flight.csv|flight.tlog|flight.bin> | --udp-listen <ip:port> | --serial <device>) [--proof-log proof.bin] [--trace trace.json] [--no-sleep] [--max-frames N] [--live-timeout-ms N] [--baud-rate N]"
    );
}

fn load_flight_samples(path: &Path) -> Result<Vec<FlightSample>, Box<dyn Error>> {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("tlog") => load_tlog(path),
        Some("bin") => load_binary(path),
        _ => load_csv(path),
    }
}

fn load_csv(path: &Path) -> Result<Vec<FlightSample>, Box<dyn Error>> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut header_line = String::new();
    if reader.read_line(&mut header_line)? == 0 {
        return Ok(Vec::new());
    }
    let lower_header = header_line.to_ascii_lowercase();
    if lower_header.contains("message_type")
        || lower_header.contains("mavpackettype")
        || lower_header.contains("global_position_int")
    {
        load_mavlink_csv(path)
    } else {
        load_direct_csv(path)
    }
}

fn load_direct_csv(path: &Path) -> Result<Vec<FlightSample>, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut samples = Vec::new();
    for (line_index, line) in reader.lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if line_index == 0 && line.to_ascii_lowercase().contains("timestamp") {
            continue;
        }
        let fields = split_csv_line(&line);
        if fields.len() < 10 {
            continue;
        }
        samples.push(FlightSample {
            timestamp_us: fields[0].parse()?,
            lat_deg: fields[1].parse()?,
            lon_deg: fields[2].parse()?,
            alt_m: fields[3].parse()?,
            roll_rad: fields[4].parse()?,
            pitch_rad: fields[5].parse()?,
            yaw_rad: fields[6].parse()?,
            vx_mps: fields[7].parse()?,
            vy_mps: fields[8].parse()?,
            vz_mps: fields[9].parse()?,
            command_validity_mask: fields.get(10).and_then(|v| v.parse().ok()).unwrap_or(0),
            commanded_vx_mps: fields.get(11).and_then(|v| v.parse().ok()).unwrap_or(0.0),
            commanded_vy_mps: fields.get(12).and_then(|v| v.parse().ok()).unwrap_or(0.0),
            commanded_vz_mps: fields.get(13).and_then(|v| v.parse().ok()).unwrap_or(0.0),
            commanded_heading_rad: fields
                .get(14)
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
            commanded_climb_rate_mps: fields
                .get(15)
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
            corridor_error_m: fields.get(16).and_then(|v| v.parse().ok()).unwrap_or(0.0),
            corridor_half_width_m: fields
                .get(17)
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
        });
    }
    Ok(samples)
}

fn load_mavlink_csv(path: &Path) -> Result<Vec<FlightSample>, Box<dyn Error>> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut header_line = String::new();
    if reader.read_line(&mut header_line)? == 0 {
        return Ok(Vec::new());
    }
    let headers = split_csv_line(&header_line);
    let header_index = build_header_index(&headers);
    let mut orientation = OrientationState::default();
    let mut samples = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let row = split_csv_line(&line);
        let Some(message_type) = try_get_field(
            &row,
            &header_index,
            &["message_type", "mavpackettype", "msg_name", "type"],
        )
        .map(|value| value.to_ascii_lowercase()) else {
            continue;
        };

        if message_type == "raw_imu" {
            let timestamp_us = extract_timestamp_us(&row, &header_index);
            let xgyro = try_parse_f64(&row, &header_index, &["xgyro", "gyro_x", "gyrx"])
                .unwrap_or(0.0);
            let ygyro = try_parse_f64(&row, &header_index, &["ygyro", "gyro_y", "gyry"])
                .unwrap_or(0.0);
            let zgyro = try_parse_f64(&row, &header_index, &["zgyro", "gyro_z", "gyrz"])
                .unwrap_or(0.0);
            advance_orientation(
                &mut orientation,
                timestamp_us,
                normalize_gyro_rad_per_second(xgyro),
                normalize_gyro_rad_per_second(ygyro),
                normalize_gyro_rad_per_second(zgyro),
            );
            continue;
        }

        if message_type != "global_position_int" {
            continue;
        }

        let Some(lat) = try_parse_f64(&row, &header_index, &["lat", "latitude"]) else {
            continue;
        };
        let Some(lon) = try_parse_f64(&row, &header_index, &["lon", "longitude", "lng"]) else {
            continue;
        };
        let Some(alt) = try_parse_f64(&row, &header_index, &["alt", "altitude"]) else {
            continue;
        };
        let vx = try_parse_f64(&row, &header_index, &["vx", "vel_x"]).unwrap_or(0.0);
        let vy = try_parse_f64(&row, &header_index, &["vy", "vel_y"]).unwrap_or(0.0);
        let vz = try_parse_f64(&row, &header_index, &["vz", "vel_z"]).unwrap_or(0.0);
        let sample = FlightSample {
            timestamp_us: extract_timestamp_us(&row, &header_index),
            lat_deg: normalize_degrees(lat),
            lon_deg: normalize_degrees(lon),
            alt_m: normalize_altitude_meters(alt),
            roll_rad: orientation.roll_rad,
            pitch_rad: orientation.pitch_rad,
            yaw_rad: orientation.yaw_rad,
            vx_mps: normalize_velocity_meters_per_second(vx),
            vy_mps: normalize_velocity_meters_per_second(vy),
            vz_mps: normalize_velocity_meters_per_second(vz),
            ..FlightSample::default()
        };
        samples.push(sample);
    }

    Ok(samples)
}

fn load_binary(path: &Path) -> Result<Vec<FlightSample>, Box<dyn Error>> {
    let mut file = File::open(path)?;
    let mut samples = Vec::new();
    loop {
        let mut record = [0u8; BINARY_FLIGHT_RECORD_LEN];
        match file.read_exact(&mut record) {
            Ok(()) => samples.push(FlightSample {
                timestamp_us: read_u64_le(&record[0..8]),
                lat_deg: f64::from_le_bytes(record[8..16].try_into()?),
                lon_deg: f64::from_le_bytes(record[16..24].try_into()?),
                alt_m: f64::from_le_bytes(record[24..32].try_into()?),
                roll_rad: read_f32_le(&record[32..36]) as f64,
                pitch_rad: read_f32_le(&record[36..40]) as f64,
                yaw_rad: read_f32_le(&record[40..44]) as f64,
                vx_mps: read_f32_le(&record[44..48]) as f64,
                vy_mps: read_f32_le(&record[48..52]) as f64,
                vz_mps: read_f32_le(&record[52..56]) as f64,
                ..FlightSample::default()
            }),
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(error) => return Err(error.into()),
        }
    }
    Ok(samples)
}

fn load_tlog(path: &Path) -> Result<Vec<FlightSample>, Box<dyn Error>> {
    let bytes = std::fs::read(path)?;
    let mut decoder = MavlinkDecoder::default();
    Ok(decoder.push_bytes(&bytes))
}

#[cfg(test)]
fn parse_mavlink_buffer(buffer: &[u8], orientation: &mut OrientationState) -> Vec<FlightSample> {
    let mut owned = buffer.to_vec();
    drain_mavlink_frames(&mut owned, orientation)
}

fn drain_mavlink_frames(buffer: &mut Vec<u8>, orientation: &mut OrientationState) -> Vec<FlightSample> {
    let mut samples = Vec::new();
    let mut position = 0usize;
    while position < buffer.len() {
        let stx = buffer[position];
        if stx == MAVLINK_V2_STX {
            if position + 10 > buffer.len() {
                break;
            }
            let payload_len = buffer[position + 1] as usize;
            let incompat_flags = buffer[position + 2];
            let signature_len = if incompat_flags & 0x01 != 0 { 13 } else { 0 };
            let frame_len = 10 + payload_len + 2 + signature_len;
            if position + frame_len > buffer.len() {
                break;
            }
            let msg_id = buffer[position + 7] as u32
                | ((buffer[position + 8] as u32) << 8)
                | ((buffer[position + 9] as u32) << 16);
            if let Some(crc_extra) = mavlink_crc_extra(msg_id) {
                let checksum_region = &buffer[position + 1..position + 10 + payload_len];
                let checksum_expected =
                    read_u16_le(&buffer[position + 10 + payload_len..position + 12 + payload_len]);
                if mavlink_checksum(checksum_region, crc_extra) == checksum_expected {
                    parse_mavlink_payload(
                        msg_id,
                        &buffer[position + 10..position + 10 + payload_len],
                        orientation,
                        &mut samples,
                    );
                }
            }
            position += frame_len;
            continue;
        }

        if stx == MAVLINK_V1_STX {
            if position + 6 > buffer.len() {
                break;
            }
            let payload_len = buffer[position + 1] as usize;
            let frame_len = 6 + payload_len + 2;
            if position + frame_len > buffer.len() {
                break;
            }
            let msg_id = buffer[position + 5] as u32;
            if let Some(crc_extra) = mavlink_crc_extra(msg_id) {
                let checksum_region = &buffer[position + 1..position + 6 + payload_len];
                let checksum_expected =
                    read_u16_le(&buffer[position + 6 + payload_len..position + 8 + payload_len]);
                if mavlink_checksum(checksum_region, crc_extra) == checksum_expected {
                    parse_mavlink_payload(
                        msg_id,
                        &buffer[position + 6..position + 6 + payload_len],
                        orientation,
                        &mut samples,
                    );
                }
            }
            position += frame_len;
            continue;
        }

        position += 1;
    }

    if position > 0 {
        buffer.drain(0..position);
    }

    samples
}

fn parse_mavlink_payload(
    msg_id: u32,
    payload: &[u8],
    orientation: &mut OrientationState,
    samples: &mut Vec<FlightSample>,
) {
    if msg_id == MAVLINK_MSG_ID_RAW_IMU && payload.len() >= 26 {
        let timestamp_us = read_u64_le(&payload[0..8]);
        let xgyro = normalize_gyro_rad_per_second(read_i16_le(&payload[14..16]) as f64);
        let ygyro = normalize_gyro_rad_per_second(read_i16_le(&payload[16..18]) as f64);
        let zgyro = normalize_gyro_rad_per_second(read_i16_le(&payload[18..20]) as f64);
        advance_orientation(orientation, timestamp_us, xgyro, ygyro, zgyro);
        return;
    }

    if msg_id == MAVLINK_MSG_ID_ATTITUDE && payload.len() >= 28 {
        orientation.initialized = true;
        orientation.timestamp_us = (read_u32_le(&payload[0..4]) as u64) * 1000;
        orientation.roll_rad = read_f32_le(&payload[4..8]) as f64;
        orientation.pitch_rad = read_f32_le(&payload[8..12]) as f64;
        orientation.yaw_rad = read_f32_le(&payload[12..16]) as f64;
        return;
    }

    if msg_id == MAVLINK_MSG_ID_HIGHRES_IMU && payload.len() >= 62 {
        let timestamp_us = read_u64_le(&payload[0..8]);
        let xgyro = read_f32_le(&payload[20..24]) as f64;
        let ygyro = read_f32_le(&payload[24..28]) as f64;
        let zgyro = read_f32_le(&payload[28..32]) as f64;
        advance_orientation(orientation, timestamp_us, xgyro, ygyro, zgyro);
        return;
    }

    if msg_id != MAVLINK_MSG_ID_GLOBAL_POSITION_INT || payload.len() < 28 {
        return;
    }

    samples.push(FlightSample {
        timestamp_us: (read_u32_le(&payload[0..4]) as u64) * 1000,
        lat_deg: mavlink_lat_lon_to_degrees(read_i32_le(&payload[4..8]) as f64),
        lon_deg: mavlink_lat_lon_to_degrees(read_i32_le(&payload[8..12]) as f64),
        alt_m: mavlink_altitude_to_meters(read_i32_le(&payload[12..16]) as f64),
        roll_rad: orientation.roll_rad,
        pitch_rad: orientation.pitch_rad,
        yaw_rad: orientation.yaw_rad,
        vx_mps: mavlink_velocity_to_meters_per_second(read_i16_le(&payload[20..22]) as f64),
        vy_mps: mavlink_velocity_to_meters_per_second(read_i16_le(&payload[22..24]) as f64),
        vz_mps: mavlink_velocity_to_meters_per_second(read_i16_le(&payload[24..26]) as f64),
        ..FlightSample::default()
    });
}

fn build_header_index(headers: &[String]) -> HeaderIndex {
    let mut index = HeaderIndex::new();
    for (position, header) in headers.iter().enumerate() {
        index.insert(header.trim().trim_matches('"').to_ascii_lowercase(), position);
    }
    index
}

fn try_get_field<'a>(
    row: &'a [String],
    header_index: &HeaderIndex,
    keys: &[&str],
) -> Option<&'a str> {
    for key in keys {
        if let Some(position) = header_index.get(&key.to_ascii_lowercase()) {
            if *position < row.len() {
                return Some(row[*position].as_str());
            }
        }
    }
    None
}

fn try_parse_f64(row: &[String], header_index: &HeaderIndex, keys: &[&str]) -> Option<f64> {
    let value = try_get_field(row, header_index, keys)?;
    if value.is_empty() {
        None
    } else {
        value.parse().ok()
    }
}

fn try_parse_u64(row: &[String], header_index: &HeaderIndex, keys: &[&str]) -> Option<u64> {
    let value = try_get_field(row, header_index, keys)?;
    if value.is_empty() {
        None
    } else {
        value.parse().ok()
    }
}

fn extract_timestamp_us(row: &[String], header_index: &HeaderIndex) -> u64 {
    if let Some(timestamp_us) =
        try_parse_u64(row, header_index, &["timestamp_us", "time_usec", "timeus"])
    {
        return timestamp_us;
    }
    if let Some(timestamp_ms) =
        try_parse_u64(row, header_index, &["time_boot_ms", "timestamp_ms"])
    {
        return timestamp_ms * 1000;
    }
    0
}

fn advance_orientation(
    orientation: &mut OrientationState,
    timestamp_us: u64,
    gx_rad_s: f64,
    gy_rad_s: f64,
    gz_rad_s: f64,
) {
    if !orientation.initialized {
        orientation.initialized = true;
        orientation.timestamp_us = timestamp_us;
        return;
    }
    if timestamp_us <= orientation.timestamp_us {
        return;
    }
    let dt = (timestamp_us - orientation.timestamp_us) as f64 / 1_000_000.0;
    orientation.roll_rad += gx_rad_s * dt;
    orientation.pitch_rad += gy_rad_s * dt;
    orientation.yaw_rad += gz_rad_s * dt;
    orientation.timestamp_us = timestamp_us;
}

fn normalize_degrees(value: f64) -> f64 {
    if value.abs() > 180.0 {
        value / 1.0e7
    } else {
        value
    }
}

fn normalize_altitude_meters(value: f64) -> f64 {
    if value.abs() > 10_000.0 {
        value / 1000.0
    } else {
        value
    }
}

fn normalize_velocity_meters_per_second(value: f64) -> f64 {
    if value.abs() > 100.0 {
        value / 100.0
    } else {
        value
    }
}

fn normalize_gyro_rad_per_second(value: f64) -> f64 {
    if value.abs() > 20.0 {
        value / 1000.0
    } else {
        value
    }
}

fn mavlink_lat_lon_to_degrees(value: f64) -> f64 {
    value / 1.0e7
}

fn mavlink_altitude_to_meters(value: f64) -> f64 {
    value / 1000.0
}

fn mavlink_velocity_to_meters_per_second(value: f64) -> f64 {
    value / 100.0
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        if ch == '"' {
            in_quotes = !in_quotes;
            continue;
        }
        if ch == ',' && !in_quotes {
            fields.push(current.trim().trim_matches('"').to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    fields.push(current.trim().trim_matches('"').to_string());
    fields
}

fn mavlink_crc_extra(msg_id: u32) -> Option<u8> {
    match msg_id {
        MAVLINK_MSG_ID_RAW_IMU => Some(MAVLINK_CRC_EXTRA_RAW_IMU),
        MAVLINK_MSG_ID_ATTITUDE => Some(MAVLINK_CRC_EXTRA_ATTITUDE),
        MAVLINK_MSG_ID_GLOBAL_POSITION_INT => Some(MAVLINK_CRC_EXTRA_GLOBAL_POSITION_INT),
        MAVLINK_MSG_ID_HIGHRES_IMU => Some(MAVLINK_CRC_EXTRA_HIGHRES_IMU),
        _ => None,
    }
}

fn mavlink_checksum(bytes: &[u8], crc_extra: u8) -> u16 {
    let mut crc = 0xFFFFu16;
    for byte in bytes {
        crc = mavlink_crc_accumulate(crc, *byte);
    }
    mavlink_crc_accumulate(crc, crc_extra)
}

fn mavlink_crc_accumulate(crc: u16, byte: u8) -> u16 {
    let tmp = byte ^ (crc as u8);
    let tmp = tmp ^ (tmp << 4);
    (crc >> 8) ^ ((tmp as u16) << 8) ^ ((tmp as u16) << 3) ^ ((tmp as u16) >> 4)
}

fn gps_to_local_ned(sample: FlightSample, origin: FlightSample) -> [f32; 3] {
    let lat0_rad = origin.lat_deg.to_radians();
    let lat_rad = sample.lat_deg.to_radians();
    let lon_rad = sample.lon_deg.to_radians();
    let lon0_rad = origin.lon_deg.to_radians();
    let north = (lat_rad - lat0_rad) * EARTH_RADIUS_M;
    let east = (lon_rad - lon0_rad) * EARTH_RADIUS_M * lat0_rad.cos();
    let down = -(sample.alt_m - origin.alt_m);
    [north as f32, east as f32, down as f32]
}

fn integrate_inertial_position(
    previous_position: [f32; 3],
    previous: FlightSample,
    current: FlightSample,
) -> [f32; 3] {
    let dt = timestamp_delta_seconds(previous.timestamp_us, current.timestamp_us);
    [
        previous_position[0] + (current.vx_mps * dt as f64) as f32,
        previous_position[1] + (current.vy_mps * dt as f64) as f32,
        previous_position[2] + (-current.vz_mps * dt as f64) as f32,
    ]
}

fn compute_gps_velocity(
    previous_position: [f32; 3],
    current_position: [f32; 3],
    previous_timestamp_us: u64,
    current_timestamp_us: u64,
) -> [f32; 3] {
    let dt = timestamp_delta_seconds(previous_timestamp_us, current_timestamp_us);
    if dt <= 0.0 {
        return [0.0; 3];
    }
    [
        (current_position[0] - previous_position[0]) / dt,
        (current_position[1] - previous_position[1]) / dt,
        (current_position[2] - previous_position[2]) / dt,
    ]
}

fn is_gps_active(sample: &FlightSample) -> bool {
    !(sample.lat_deg.abs() < 1.0e-6
        && sample.lon_deg.abs() < 1.0e-6
        && sample.alt_m.abs() < 1.0e-3)
}

fn timestamp_delta_seconds(previous_us: u64, current_us: u64) -> f32 {
    if current_us <= previous_us {
        0.0
    } else {
        (current_us - previous_us) as f32 / 1_000_000.0
    }
}

fn read_i16_le(bytes: &[u8]) -> i16 {
    i16::from_le_bytes([bytes[0], bytes[1]])
}

fn read_u16_le(bytes: &[u8]) -> u16 {
    u16::from_le_bytes([bytes[0], bytes[1]])
}

fn read_u32_le(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn read_i32_le(bytes: &[u8]) -> i32 {
    i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn read_u64_le(bytes: &[u8]) -> u64 {
    u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ])
}

fn read_f32_le(bytes: &[u8]) -> f32 {
    f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mavlink_v2_frame(msg_id: u32, payload: &[u8]) -> Vec<u8> {
        let mut frame = Vec::with_capacity(10 + payload.len() + 2);
        frame.push(MAVLINK_V2_STX);
        frame.push(payload.len() as u8);
        frame.push(0);
        frame.push(0);
        frame.push(1);
        frame.push(1);
        frame.push(1);
        frame.push((msg_id & 0xFF) as u8);
        frame.push(((msg_id >> 8) & 0xFF) as u8);
        frame.push(((msg_id >> 16) & 0xFF) as u8);
        frame.extend_from_slice(payload);
        let crc_extra = mavlink_crc_extra(msg_id).expect("supported test message");
        let checksum = mavlink_checksum(&frame[1..], crc_extra);
        frame.extend_from_slice(&checksum.to_le_bytes());
        frame
    }

    #[test]
    fn parses_v2_mavlink_raw_imu_and_position() {
        let mut raw_imu = [0u8; 26];
        raw_imu[0..8].copy_from_slice(&1_000_000u64.to_le_bytes());
        raw_imu[14..16].copy_from_slice(&15i16.to_le_bytes());
        raw_imu[16..18].copy_from_slice(&(-10i16).to_le_bytes());
        raw_imu[18..20].copy_from_slice(&5i16.to_le_bytes());

        let mut gps = [0u8; 28];
        gps[0..4].copy_from_slice(&1_050u32.to_le_bytes());
        gps[4..8].copy_from_slice(&302_672_000i32.to_le_bytes());
        gps[8..12].copy_from_slice(&(-977_431_000i32).to_le_bytes());
        gps[12..16].copy_from_slice(&120_000i32.to_le_bytes());
        gps[20..22].copy_from_slice(&1_180i16.to_le_bytes());
        gps[22..24].copy_from_slice(&60i16.to_le_bytes());
        gps[24..26].copy_from_slice(&(-2i16).to_le_bytes());

        let mut buffer = Vec::new();
        buffer.extend_from_slice(&mavlink_v2_frame(MAVLINK_MSG_ID_RAW_IMU, &raw_imu));
        buffer.extend_from_slice(&mavlink_v2_frame(MAVLINK_MSG_ID_GLOBAL_POSITION_INT, &gps));

        let mut orientation = OrientationState::default();
        let samples = parse_mavlink_buffer(&buffer, &mut orientation);
        assert_eq!(samples.len(), 1);
        assert!((samples[0].lat_deg - 30.2672).abs() < 1.0e-4);
        assert!((samples[0].lon_deg + 97.7431).abs() < 1.0e-4);
        assert!((samples[0].alt_m - 120.0).abs() < 1.0e-4);
        assert!((samples[0].vx_mps - 11.8).abs() < 1.0e-4);
        assert!((samples[0].vy_mps - 0.6).abs() < 1.0e-4);
        assert!((samples[0].vz_mps + 0.02).abs() < 1.0e-4);
    }

    #[test]
    fn extracts_timestamp_from_mavlink_csv_fields() {
        let headers = vec![
            "message_type".to_string(),
            "time_boot_ms".to_string(),
            "lat".to_string(),
        ];
        let index = build_header_index(&headers);
        let row = vec![
            "GLOBAL_POSITION_INT".to_string(),
            "1234".to_string(),
            "0".to_string(),
        ];
        assert_eq!(extract_timestamp_us(&row, &index), 1_234_000);
    }

    #[test]
    fn drops_packets_with_invalid_crc() {
        let mut gps = [0u8; 28];
        gps[0..4].copy_from_slice(&1_050u32.to_le_bytes());
        gps[4..8].copy_from_slice(&302_672_000i32.to_le_bytes());
        gps[8..12].copy_from_slice(&(-977_431_000i32).to_le_bytes());
        gps[12..16].copy_from_slice(&120_000i32.to_le_bytes());
        gps[20..22].copy_from_slice(&1_180i16.to_le_bytes());
        gps[22..24].copy_from_slice(&60i16.to_le_bytes());
        gps[24..26].copy_from_slice(&(-2i16).to_le_bytes());

        let mut frame = mavlink_v2_frame(MAVLINK_MSG_ID_GLOBAL_POSITION_INT, &gps);
        let checksum_index = frame.len() - 2;
        frame[checksum_index] ^= 0xFF;

        let mut orientation = OrientationState::default();
        let samples = parse_mavlink_buffer(&frame, &mut orientation);
        assert!(samples.is_empty());
    }

    #[test]
    fn attitude_message_updates_orientation() {
        let mut attitude = [0u8; 28];
        attitude[0..4].copy_from_slice(&1_250u32.to_le_bytes());
        attitude[4..8].copy_from_slice(&(0.15f32).to_le_bytes());
        attitude[8..12].copy_from_slice(&(-0.05f32).to_le_bytes());
        attitude[12..16].copy_from_slice(&(0.30f32).to_le_bytes());

        let mut gps = [0u8; 28];
        gps[0..4].copy_from_slice(&1_300u32.to_le_bytes());
        gps[4..8].copy_from_slice(&302_672_000i32.to_le_bytes());
        gps[8..12].copy_from_slice(&(-977_431_000i32).to_le_bytes());
        gps[12..16].copy_from_slice(&120_000i32.to_le_bytes());
        gps[20..22].copy_from_slice(&1_180i16.to_le_bytes());
        gps[22..24].copy_from_slice(&60i16.to_le_bytes());
        gps[24..26].copy_from_slice(&(-2i16).to_le_bytes());

        let mut buffer = Vec::new();
        buffer.extend_from_slice(&mavlink_v2_frame(MAVLINK_MSG_ID_ATTITUDE, &attitude));
        buffer.extend_from_slice(&mavlink_v2_frame(MAVLINK_MSG_ID_GLOBAL_POSITION_INT, &gps));

        let mut orientation = OrientationState::default();
        let samples = parse_mavlink_buffer(&buffer, &mut orientation);
        assert_eq!(samples.len(), 1);
        assert!((samples[0].roll_rad - 0.15).abs() < 1.0e-6);
        assert!((samples[0].pitch_rad + 0.05).abs() < 1.0e-6);
        assert!((samples[0].yaw_rad - 0.30).abs() < 1.0e-6);
    }

    #[test]
    fn incremental_decoder_handles_split_frames() {
        let mut gps = [0u8; 28];
        gps[0..4].copy_from_slice(&1_050u32.to_le_bytes());
        gps[4..8].copy_from_slice(&302_672_000i32.to_le_bytes());
        gps[8..12].copy_from_slice(&(-977_431_000i32).to_le_bytes());
        gps[12..16].copy_from_slice(&120_000i32.to_le_bytes());
        gps[20..22].copy_from_slice(&1_180i16.to_le_bytes());
        gps[22..24].copy_from_slice(&60i16.to_le_bytes());
        gps[24..26].copy_from_slice(&(-2i16).to_le_bytes());

        let frame = mavlink_v2_frame(MAVLINK_MSG_ID_GLOBAL_POSITION_INT, &gps);
        let split = frame.len() / 2;

        let mut decoder = MavlinkDecoder::default();
        let first = decoder.push_bytes(&frame[..split]);
        let second = decoder.push_bytes(&frame[split..]);

        assert!(first.is_empty());
        assert_eq!(second.len(), 1);
        assert!((second[0].lat_deg - 30.2672).abs() < 1.0e-4);
    }
}

# RTVLAS Shadow-Mode Flight Test Plan

## Purpose

This document defines the recommended flight-test plan for evaluating RTVLAS on
a real UAV prototype in **shadow mode**.

Shadow mode means:

- RTVLAS ingests live onboard telemetry
- RTVLAS computes integrity verdicts in real time
- RTVLAS records proof logs and traces
- RTVLAS does not command the aircraft
- the autopilot remains fully authoritative

The purpose of the plan is to generate credible airborne evidence while keeping
program risk low.

## 1. Test Objectives

Primary objectives:

- verify that RTVLAS runs stably onboard a real UAV platform
- verify that RTVLAS remains materially quiet during nominal flight
- verify that live telemetry timing and format are correctly ingested
- verify that proof logs and session hashes survive complete sorties
- characterize trust-score and alert behavior under realistic maneuvering

Secondary objectives:

- measure CPU load, memory load, and storage load in flight
- collect nominal-flight data for threshold retuning
- validate advisory-output behavior for later GCS integration

## 2. Test Philosophy

The first real-aircraft evaluation should prioritize:

- safety
- repeatability
- observability
- credibility

The point of the first flights is not to prove full anti-spoofing dominance in
live contested RF. The point is to prove that RTVLAS can fly onboard, stay
stable, and produce trustworthy evidence while observing real aircraft motion
and timing.

## 3. Test Stages

### Stage 0: Bench Validation

Goals:

- verify install and startup procedure
- verify telemetry ingest with live connected avionics
- verify proof-log generation
- verify trace export
- verify no blocking or log-path instability

Pass criteria:

- service launches cleanly
- telemetry stream remains continuous for at least 30 minutes
- no process crash
- proof log validates structurally

### Stage 1: Hardware-In-The-Loop

Goals:

- verify parity between offline replay and live autopilot telemetry output
- validate timestamp behavior and clock mapping
- validate companion-computer link behavior under realistic load

Pass criteria:

- frame continuity maintained through full replay
- trust and decision outputs match expected replay envelope
- no unrecoverable transport errors

### Stage 2: Ground / Tether / Captive Run

Goals:

- validate airborne power-up sequence
- verify logs and proof chain through actual platform startup
- observe behavior during motor vibration and preflight activity

Pass criteria:

- no false `REJECT`
- no service instability
- bounded CPU and storage use

### Stage 3: Nominal Shadow Flights

Goals:

- collect real airborne nominal data
- characterize false positives
- measure compute load in actual operation

Pass criteria:

- no sustained false `REJECT`
- only bounded `FLAG` activity if any
- complete proof and trace capture for all sorties

### Stage 4: Controlled Integrity Stress Flights

Goals:

- evaluate system behavior under preplanned but safe stress conditions
- validate response to degraded GPS quality, aggressive maneuvering, and timing
  irregularity in approved test conditions

Pass criteria:

- detector remains interpretable
- nominal maneuvering does not look like spoofing
- fault-like conditions produce measurable trust erosion or alerts as expected

## 4. Recommended Flight-Test Configuration

### Aircraft

- sponsor-approved small UAV
- Blue UAS / NDAA-compliant or equivalent accepted surrogate preferred

### Autopilot

- PX4 / ArduPilot-class test autopilot or equivalent

### RTVLAS Compute

- Linux companion computer
- RTOS / MCU deployment deferred

### Telemetry Link

- wired or internally bridged telemetry preferred for first flights
- avoid dependence on lossy external radio-only transport for primary onboard
  ingest

## 5. Telemetry Streams To Record

Always record:

- flight-controller local position estimate
- local velocity estimate
- GPS position
- GPS velocity
- GPS quality metrics
- IMU accel
- IMU gyro
- barometric altitude if available
- rangefinder / lidar altitude if available
- airspeed if fixed-wing
- RTVLAS trust score
- RTVLAS decision
- RTVLAS health mask
- RTVLAS temporal status
- proof-log file

Engineering / optional:

- full trace export
- CPU/memory telemetry from companion computer
- companion uptime and watchdog state

## 6. Test Matrix

### 6.1 Nominal Sorties

Profiles:

- hover / low-speed loiter
- straight and level transit
- moderate waypoint turns
- climb / descent
- return-to-home pattern

Purpose:

- establish clean baseline across representative motion

### 6.2 Dynamic Maneuver Sorties

Profiles:

- aggressive but safe turns
- rapid climb / descent
- stop-and-go transitions for multirotor
- speed changes for fixed-wing

Purpose:

- ensure detector does not confuse normal dynamic flight for spoofing

### 6.3 Degraded-Condition Sorties

Conditions:

- low satellite geometry periods if naturally available
- partial GPS dropout in approved replay / injection environment
- approved lab or range timing irregularity replay

Purpose:

- characterize trust erosion and alert behavior without granting RTVLAS control
  authority

## 7. What To Avoid In First Flights

Do not use first flights to attempt:

- real live contested-RF offensive testing without authorization
- autonomous mitigation authority
- induced control-mode switching from RTVLAS outputs
- complex multi-domain sensor dependencies not yet validated on the bench

## 8. Outputs To Capture Per Sortie

Per sortie package:

- raw flight-controller log
- RTVLAS proof log
- RTVLAS trace export if enabled
- build metadata
- session hash
- operator notes
- environmental notes
- GPS conditions
- route / sortie identifier

This package is the artifact that supports government review.

## 9. Pass / Fail Criteria

### 9.1 Bench and HIL

Fail if:

- process crashes
- proof log corrupts
- ingest stalls
- timestamps drift incorrectly

### 9.2 Nominal Flight

Fail if:

- sustained false `REJECT` occurs
- proof chain breaks
- CPU or storage use becomes operationally unsafe
- companion instability affects aircraft operation

### 9.3 Stress Flight

Fail if:

- detector response is uninterpretable
- false positives dominate nominal maneuver phases
- trust score is unstable without corresponding measurable anomalies

## 10. Flight-Test Safety Rules

Required rules:

- RTVLAS has no control authority in shadow mode
- autopilot can fly full mission without RTVLAS
- companion-computer failure must not affect aircraft control
- all flights remain within authorized test procedures and platform safety
  rules
- all spoofing or timing disturbance testing must occur only in authorized
  environments

## 11. Recommended Sequence of Sorties

1. bench connection validation
2. powered ground run
3. short nominal hover / circuit
4. full nominal mission profile
5. dynamic maneuver profile
6. approved degraded-condition profile

This sequence should not be collapsed. The quiet nominal baseline is essential
before any fault-like scenario is credible.

## 12. Metrics To Report After Flight

For each sortie:

- number of `FLAG` frames
- number of `REJECT` frames
- first alert time
- first reject time
- peak risk score
- minimum trust score
- CPU average / peak
- memory average / peak
- proof-log validity
- trace completeness if enabled

Across the campaign:

- nominal false-positive rate
- alert stability across environment classes
- latency consistency
- storage growth rate

## 13. Exit Criteria For Advisory Mode

RTVLAS may graduate from shadow mode to advisory mode only after:

- multiple nominal sorties complete without sustained false rejects
- stress sorties produce interpretable and expected behavior
- companion-computer operation is stable
- proof integrity is consistently valid
- operator display requirements are defined
- sponsor agrees with advisory-mode progression

## 14. Summary

The correct first real-UAV test campaign for RTVLAS is a disciplined shadow-
mode campaign focused on proving:

- stable airborne operation
- quiet behavior on nominal flight
- trustworthy logging and proof artifacts
- interpretable behavior under controlled stress

That is the evidence base needed before any stronger integration claim is
credible.

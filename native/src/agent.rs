// SPDX-License-Identifier: Apache-2.0
//
// Copyright (c) 2025 RTVLAS contributors

use std::path::Path;

use crate::engine::{FrameTrace, RtvlasCore};
use crate::logging::{ProofLog, TraceLog};
use crate::types::{
    RTVLAS_DECISION_BLACKOUT, RTVLAS_DECISION_REJECT, RtvlasFrameInput, RtvlasFrameOutput,
    RtvlasPlatformLimits, RtvlasRecoveryEstimate,
};

pub struct RtvlasEngine {
    core: RtvlasCore,
    proof_log: Option<ProofLog>,
    trace_log: Option<TraceLog>,
}

impl Default for RtvlasEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RtvlasEngine {
    pub fn new() -> Self {
        Self {
            core: RtvlasCore::new(),
            proof_log: None,
            trace_log: None,
        }
    }

    pub fn set_proof_log_path<P: AsRef<Path>>(&mut self, path: P) -> std::io::Result<()> {
        self.proof_log = Some(ProofLog::open(path)?);
        Ok(())
    }

    pub fn set_trace_export_path<P: AsRef<Path>>(&mut self, path: P) -> std::io::Result<()> {
        self.trace_log = Some(TraceLog::open(path)?);
        Ok(())
    }

    pub fn process(
        &mut self,
        frame: &RtvlasFrameInput,
        limits: &RtvlasPlatformLimits,
    ) -> RtvlasFrameOutput {
        let output = self.core.process(frame, limits);
        let trace = self.core.last_trace();

        if let Some(trace_log) = self.trace_log.as_mut() {
            let _ = trace_log.append(&trace);
        }

        if matches!(output.decision, RTVLAS_DECISION_REJECT | RTVLAS_DECISION_BLACKOUT) {
            if let Some(proof_log) = self.proof_log.as_mut() {
                let event_hmac =
                    self.core
                        .compute_event_hmac(frame.frame_id, trace.residual_peak, output.decision);
                let _ = proof_log.append(frame.frame_id, trace.residual_peak, event_hmac);
            }
        }

        output
    }

    pub fn current_trust_score(&self) -> f32 {
        self.core.current_trust_score()
    }

    pub fn session_hash(&self) -> [u8; 32] {
        self.core.session_hash()
    }

    pub fn health_mask(&self) -> u32 {
        self.core.health_mask()
    }

    pub fn temporal_status(&self) -> u32 {
        self.core.temporal_status()
    }

    pub fn simulated_severity(&self) -> u32 {
        self.core.simulated_severity()
    }

    pub fn recovery_estimate(&self) -> RtvlasRecoveryEstimate {
        self.core.recovery_estimate()
    }

    pub fn last_trace(&self) -> FrameTrace {
        self.core.last_trace()
    }
}

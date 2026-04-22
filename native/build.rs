// SPDX-License-Identifier: MIT
//
// Copyright (c) 2025 Rishi-Mad

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../.git/HEAD");

    let timestamp = command_output("date", &["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .unwrap_or_else(|| "unknown-build-time".to_string());
    let git_hash = command_output("git", &["rev-parse", "--short=12", "HEAD"])
        .unwrap_or_else(|| "unknown-git".to_string());

    println!("cargo:rustc-env=RTVLAS_BUILD_TIMESTAMP={timestamp}");
    println!("cargo:rustc-env=RTVLAS_GIT_HASH={git_hash}");
}

fn command_output(binary: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(binary).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8(output.stdout).ok()?;
    Some(value.trim().to_string())
}

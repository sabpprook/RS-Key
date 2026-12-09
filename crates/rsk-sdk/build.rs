// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Resolve the reported device firmware version (its consumers are listed on
//! `rsk_sdk::FIRMWARE_VERSION`). `FW_VERSION=X.Y.Z` overrides the default
//! 5.8.0; emitted as `PK_FW_VERSION_{MAJOR,MINOR,PATCH}` for `env!`.
use std::env;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    resolve_fw_version();
    resolve_form_factor();
}

fn resolve_fw_version() {
    println!("cargo:rerun-if-env-changed=FW_VERSION");

    let raw = env::var("FW_VERSION").unwrap_or_else(|_| "5.8.0".into());
    let parts: Vec<&str> = raw.trim().split('.').collect();
    assert!(
        (1..=3).contains(&parts.len()),
        "FW_VERSION={raw:?} must be X, X.Y, or X.Y.Z"
    );
    let component = |i: usize| -> u8 {
        match parts.get(i) {
            None => 0,
            Some(s) => s.trim().parse::<u8>().unwrap_or_else(|_| {
                panic!("FW_VERSION={raw:?}: component {s:?} is not an integer 0..=255")
            }),
        }
    };
    let (major, minor, patch) = (component(0), component(1), component(2));

    println!("cargo:rustc-env=PK_FW_VERSION_MAJOR={major}");
    println!("cargo:rustc-env=PK_FW_VERSION_MINOR={minor}");
    println!("cargo:rustc-env=PK_FW_VERSION_PATCH={patch}");
}

fn resolve_form_factor() {
    println!("cargo:rerun-if-env-changed=FORM_FACTOR");

    let raw = env::var("FORM_FACTOR").unwrap_or_else(|_| "1".into());
    let form_factor = raw.trim().parse::<u8>().unwrap_or_else(|_| {
        panic!("FORM_FACTOR={raw:?} must be an integer 1..=7")
    });
    assert!(
        (1..=7).contains(&form_factor),
        "FORM_FACTOR={raw:?} must be in 1..=7 \
        (1=UsbAKeychain, 2=UsbANano, 3=UsbCKeychain, 4=UsbCNano, \
        5=UsbCLightning, 6=UsbABiometricKeychain, 7=UsbCBiometricKeychain)"
    );

    println!("cargo:rustc-env=PK_FORM_FACTOR={form_factor}");
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use std::env;
use std::path::PathBuf;

fn main() {
    // Tell cargo to invalidate the built crate whenever the wrapper changes
    println!("cargo:rerun-if-changed=build.rs");

    // Link against xpcomglue
    let out_dir = env::var("OUT_DIR").unwrap();
    let objdir = env::var("OBJDIR").unwrap_or_else(|_| {
        // Try to find the objdir from the current directory
        let mut path = PathBuf::from(env::current_dir().unwrap());
        path.pop(); // shell_service
        path.pop(); // rust
        path.pop(); // shell
        path.pop(); // components
        path.pop(); // browser
        path.push("objdir");
        path.to_string_lossy().to_string()
    });

    // Add the xpcomglue library path
    println!("cargo:rustc-link-search=native={}/dist/bin", objdir);
    println!("cargo:rustc-link-lib=dylib=xpcomglue");

    // On Windows, we also need to link against xpcom
    if cfg!(target_os = "windows") {
        println!("cargo:rustc-link-lib=dylib=xpcom");
    }

    // On macOS, link the frameworks needed for the native shell service
    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-lib=framework=CoreFoundation");
        println!("cargo:rustc-link-lib=framework=LaunchServices");
        println!("cargo:rustc-link-lib=framework=ServiceManagement");
        println!("cargo:rustc-link-lib=framework=AppKit");
    }

    // Include the generated XPCOM bindings
    let xpcrs_dir = format!("{}/dist/xpcrs/bt", objdir);
    println!("cargo:include={}", xpcrs_dir);

    // Set up the Rust compiler flags for the Mozilla build
    if let Ok(cargo_rustc_flags) = env::var("CARGO_RUSTC_FLAGS") {
        for flag in cargo_rustc_flags.split_whitespace() {
            println!("cargo:rustc-flag={}", flag);
        }
    }

    // Handle feature flags
    if cfg!(feature = "windows") {
        println!("cargo:rustc-cfg=feature=\"windows\"");
    }
    if cfg!(feature = "macos") {
        println!("cargo:rustc-cfg=feature=\"macos\"");
    }
    if cfg!(feature = "linux") {
        println!("cargo:rustc-cfg=feature=\"linux\"");
    }
}
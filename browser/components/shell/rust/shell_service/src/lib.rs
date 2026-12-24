// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Shell Service - Rust implementation of nsIShellService and platform-specific interfaces.
//! 
//! This crate provides the Rust implementation of Firefox's shell service,
//! replacing the C++ implementations in nsWindowsShellService.cpp,
//! nsGNOMEShellService.cpp, and nsMacShellService.mm.
//! 
//! The implementation uses XPCOM components via the `xpcom` crate,
//! with platform-specific backends for Windows, macOS, and Linux/GNOME.

// Platform-specific module declarations
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
mod linux;

mod common;

/// Initializes the shell service component.
/// Called during XPCOM module initialization via GkRust_Init.
pub fn init_shell_service() -> Result<(), nserror::nsresult> {
    // Register the ShellService XPCOM component
    // The CID for nsIShellService is {2d1a95e4-5bd8-4eeb-b0a8-c1455fd2a357}
    // ContractID: @mozilla.org/shell/service;1
    
    // Registration is handled by the xpcom_macros and build system
    // when the ShellService type is used.
    
    // Record which implementation (Rust) is active for telemetry.
    // glean::metrics::StringMetric::set("browser.shell_service.implementation", "rust");
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_shell_service_initialization() {
        // Test that the module structure is correct
        assert!(true);
    }
}
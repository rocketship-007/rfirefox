// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Linux/GNOME default browser detection and registration.
//! 
//! Phase 1: Uses FFI to existing C++ nsGNOMEShellDBusHelper.
//! Phase 2: Will use pure Rust zbus crate.

use crate::common::{ShellError, dispatch::dispatch_to_main_thread};
use crate::linux::shell_service::GNOMEShellService;

impl GNOMEShellService {
    /// Checks if Firefox is the default browser for HTTP/HTTPS.
    pub(super) fn is_default_browser_impl(&self) -> Result<bool, ShellError> {
        dispatch_to_main_thread(|| {
            self.check_default_browser_ffi()
        })
    }

    /// Sets Firefox as the default browser using xdg-settings/GSettings.
    pub(super) fn set_default_browser_impl(&self, claim_all: bool, _for_all_users: bool) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.register_as_default_browser_ffi(claim_all)
        })
    }

    /// Checks default browser status via FFI to C++ helper (Phase 1).
    fn check_default_browser_ffi(&self) -> Result<bool, ShellError> {
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Call C++ nsGNOMEShellDBusHelper via FFI
            // This is a placeholder - actual FFI calls would go here
            Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Registers Firefox as default browser via FFI to C++ helper (Phase 1).
    fn register_as_default_browser_ffi(&self, claim_all: bool) -> Result<(), ShellError> {
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Call C++ nsGNOMEShellDBusHelper via FFI
            // This is a placeholder - actual FFI calls would go here
            Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_linux_protocol_validation() {
        use crate::common::util::validate_protocol_scheme;
        
        assert!(validate_protocol_scheme("http").is_ok());
        assert!(validate_protocol_scheme("https").is_ok());
        assert!(validate_protocol_scheme("firefoxurl").is_ok());
    }
}
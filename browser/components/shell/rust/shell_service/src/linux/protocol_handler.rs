// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Linux/GNOME protocol handler registration.
//! 
//! Phase 1: Uses FFI to existing C++ nsGNOMEShellDBusHelper.
//! Phase 2: Will use pure Rust zbus crate for .desktop MimeType/X-Scheme-Handler.

use crate::common::{ShellError, types::ProtocolRegistration, dispatch::dispatch_to_main_thread};
use crate::common::util::{validate_protocol_scheme, validate_protocol_url};
use crate::linux::shell_service::GNOMEShellService;

impl GNOMEShellService {
    /// Registers Firefox as handler for standard web protocols (http, https).
    pub(super) fn register_protocol_handlers_impl(&self) -> Result<(), ShellError> {
        dispatch_to_main_thread(|| {
            self.register_standard_protocols_ffi()
        })
    }

    /// Unregisters Firefox as handler for standard web protocols.
    pub(super) fn unregister_protocol_handlers_impl(&self) -> Result<(), ShellError> {
        dispatch_to_main_thread(|| {
            self.unregister_standard_protocols_ffi()
        })
    }

    /// Registers a custom protocol (e.g., firefoxurl).
    pub(super) fn register_custom_protocol_impl(&self, registration: ProtocolRegistration) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.register_protocol_ffi(&registration)
        })
    }

    /// Unregisters a custom protocol.
    pub(super) fn unregister_custom_protocol_impl(&self, protocol: &str) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.unregister_protocol_ffi(protocol)
        })
    }

    /// Checks if a protocol is registered to Firefox.
    pub(super) fn is_protocol_registered_impl(&self, protocol: &str) -> Result<bool, ShellError> {
        dispatch_to_main_thread(move || {
            self.check_protocol_registered_ffi(protocol)
        })
    }

    /// Opens a URL in Firefox.
    pub(super) fn open_url_impl(&self, url: &str) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.open_url_ffi(url)
        })
    }

    /// Registers standard web protocols (http, https) via FFI (Phase 1).
    fn register_standard_protocols_ffi(&self) -> Result<(), ShellError> {
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Call C++ nsGNOMEShellDBusHelper via FFI
            Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Unregisters standard web protocols.
    fn unregister_standard_protocols_ffi(&self) -> Result<(), ShellError> {
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Call C++ nsGNOMEShellDBusHelper via FFI
            Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Registers a custom protocol via FFI (Phase 1).
    fn register_protocol_ffi(&self, registration: &ProtocolRegistration) -> Result<(), ShellError> {
        validate_protocol_scheme(&registration.protocol)?;
        
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Call C++ nsGNOMEShellDBusHelper via FFI
            Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Unregisters a custom protocol via FFI (Phase 1).
    fn unregister_protocol_ffi(&self, protocol: &str) -> Result<(), ShellError> {
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Call C++ nsGNOMEShellDBusHelper via FFI
            Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Checks if a protocol is registered to Firefox via FFI (Phase 1).
    fn check_protocol_registered_ffi(&self, protocol: &str) -> Result<bool, ShellError> {
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Call C++ nsGNOMEShellDBusHelper via FFI
            Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Opens a URL in Firefox via FFI (Phase 1).
    fn open_url_ffi(&self, url: &str) -> Result<(), ShellError> {
        validate_protocol_url(url)?;
        
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Call C++ nsGNOMEShellDBusHelper via FFI
            // Or use xdg-open / gio launch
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
    use crate::common::types::ProtocolRegistration;
    use crate::common::util::validate_protocol_scheme;

    #[test]
    fn test_protocol_registration_validation() {
        let reg = ProtocolRegistration {
            protocol: "testproto".to_string(),
            command: "firefox -url %1".to_string(),
            description: "Test Protocol".to_string(),
            icon: None,
            scope: crate::common::types::RegistrationScope::User,
        };
        
        assert!(validate_protocol_scheme(&reg.protocol).is_ok());
    }

    #[test]
    fn test_invalid_protocol_schemes() {
        assert!(validate_protocol_scheme("").is_err());
        assert!(validate_protocol_scheme("123proto").is_err());
        assert!(validate_protocol_scheme("invalid@proto").is_err());
    }
}
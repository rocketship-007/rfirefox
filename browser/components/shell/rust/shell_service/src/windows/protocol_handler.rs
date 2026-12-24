// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Windows protocol handler registration.
//! 
//! Uses registry for protocol registration (http, https, firefoxurl).

use crate::common::{ShellError, types::ProtocolRegistration, dispatch::dispatch_to_main_thread};
use crate::common::util::{validate_protocol_scheme, validate_protocol_url};
use crate::windows::shell_service::WindowsShellService;

#[cfg(target_os = "windows")]
use windows::Win32::System::Registry::*;
#[cfg(target_os = "windows")]
use windows::core::HSTRING;

impl WindowsShellService {
    /// Registers Firefox as handler for standard web protocols (http, https).
    pub(super) fn register_protocol_handlers_impl(&self) -> Result<(), ShellError> {
        dispatch_to_main_thread(|| {
            self.register_standard_protocols()
        })
    }

    /// Unregisters Firefox as handler for standard web protocols.
    pub(super) fn unregister_protocol_handlers_impl(&self) -> Result<(), ShellError> {
        dispatch_to_main_thread(|| {
            self.unregister_standard_protocols()
        })
    }

    /// Registers a custom protocol (e.g., firefoxurl).
    pub(super) fn register_custom_protocol_impl(&self, registration: ProtocolRegistration) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.register_protocol_inner(&registration)
        })
    }

    /// Unregisters a custom protocol.
    pub(super) fn unregister_custom_protocol_impl(&self, protocol: &str) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.unregister_protocol_inner(protocol)
        })
    }

    /// Checks if a protocol is registered to Firefox.
    pub(super) fn is_protocol_registered_impl(&self, protocol: &str) -> Result<bool, ShellError> {
        dispatch_to_main_thread(move || {
            self.check_protocol_registered_inner(protocol)
        })
    }

    /// Registers standard web protocols (http, https) via registry.
    fn register_standard_protocols(&self) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            // Register http
            self.register_protocol_registry("http", "FirefoxHTML", "URL:HyperText Transfer Protocol")?;
            // Register https
            self.register_protocol_registry("https", "FirefoxHTML", "URL:HyperText Transfer Protocol Secure")?;
            // Register firefoxurl custom protocol
            self.register_protocol_registry("firefoxurl", "FirefoxURL", "Firefox Custom Protocol")?;
            
            Ok(())
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Unregisters standard web protocols.
    fn unregister_standard_protocols(&self) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            // Note: OS handles http/https unregistration when another browser becomes default
            // We only unregister custom protocols
            self.unregister_protocol_registry("firefoxurl")?;
            Ok(())
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Registers a protocol in the Windows registry.
    fn register_protocol_registry(&self, protocol: &str, prog_id: &str, description: &str) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            use std::path::PathBuf;
            use crate::common::util::generate_protocol_command;
            
            // Get Firefox executable path
            let exe_path = self.get_application_path_inner()?;
            let command = generate_protocol_command(&exe_path, &format!("{}://test", protocol))?;
            
            unsafe {
                // Create protocol key: HKEY_CURRENT_USER\Software\Classes\<protocol>
                let protocol_key_path = format!(r"Software\Classes\{}", protocol);
                let protocol_key = HSTRING::from(protocol_key_path.as_str());
                
                let mut key_handle = 0;
                let result = RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    &protocol_key,
                    0,
                    None,
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    None,
                    &mut key_handle,
                    None,
                );
                
                if result != ERROR_SUCCESS {
                    return Err(ShellError::ComError(format!("Failed to create protocol key: {}", result)));
                }
                
                // Set default value (description)
                let desc = HSTRING::from(description);
                RegSetValueExW(
                    key_handle,
                    &HSTRING::from(""),
                    0,
                    REG_SZ,
                    desc.as_wide().as_ptr() as *const u8,
                    (desc.len() * 2) as u32,
                );
                
                // Set "URL Protocol" string value (empty value indicates this is a URL protocol)
                let empty = HSTRING::from("");
                RegSetValueExW(
                    key_handle,
                    &HSTRING::from("URL Protocol"),
                    0,
                    REG_SZ,
                    empty.as_wide().as_ptr() as *const u8,
                    0,
                );
                
                // Create shell\open\command subkey
                let command_key_path = format!(r"Software\Classes\{}\shell\open\command", protocol);
                let command_key = HSTRING::from(command_key_path.as_str());
                
                let mut cmd_handle = 0;
                let result = RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    &command_key,
                    0,
                    None,
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    None,
                    &mut cmd_handle,
                    None,
                );
                
                if result != ERROR_SUCCESS {
                    return Err(ShellError::ComError(format!("Failed to create command key: {}", result)));
                }
                
                // Set command value
                let cmd = HSTRING::from(command.as_str());
                RegSetValueExW(
                    cmd_handle,
                    &HSTRING::from(""),
                    0,
                    REG_SZ,
                    cmd.as_wide().as_ptr() as *const u8,
                    (cmd.len() * 2) as u32,
                );
                
                // Also register the ProgID
                let prog_id_path = format!(r"Software\Classes\{}", prog_id);
                let prog_id_key = HSTRING::from(prog_id_path.as_str());
                
                let mut prog_handle = 0;
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    &prog_id_key,
                    0,
                    None,
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    None,
                    &mut prog_handle,
                    None,
                );
                
                RegSetValueExW(
                    prog_handle,
                    &HSTRING::from(""),
                    0,
                    REG_SZ,
                    HSTRING::from("Firefox Document").as_wide().as_ptr() as *const u8,
                    ("Firefox Document".len() * 2) as u32,
                );
                
                Ok(())
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Unregisters a protocol from the Windows registry.
    fn unregister_protocol_registry(&self, protocol: &str) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            unsafe {
                let protocol_key_path = format!(r"Software\Classes\{}", protocol);
                let protocol_key = HSTRING::from(protocol_key_path.as_str());
                
                // Delete the entire protocol key tree
                let result = RegDeleteTreeW(HKEY_CURRENT_USER, &protocol_key);
                
                if result != ERROR_SUCCESS && result != ERROR_FILE_NOT_FOUND {
                    return Err(ShellError::ComError(format!("Failed to delete protocol key: {}", result)));
                }
                
                Ok(())
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Registers a custom protocol with full registration details.
    fn register_protocol_inner(&self, registration: &ProtocolRegistration) -> Result<(), ShellError> {
        validate_protocol_scheme(&registration.protocol)?;
        
        #[cfg(target_os = "windows")]
        {
            // Use the standard protocol registration
            self.register_protocol_registry(
                &registration.protocol,
                &format!("Firefox{}", registration.protocol.to_uppercase()),
                &registration.description
            )
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Unregisters a custom protocol.
    fn unregister_protocol_inner(&self, protocol: &str) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            self.unregister_protocol_registry(protocol)
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Checks if a protocol is registered to Firefox.
    fn check_protocol_registered_inner(&self, protocol: &str) -> Result<bool, ShellError> {
        #[cfg(target_os = "windows")]
        {
            unsafe {
                let protocol_key_path = format!(r"Software\Classes\{}\shell\open\command", protocol);
                let protocol_key = HSTRING::from(protocol_key_path.as_str());
                
                let mut key_handle = 0;
                let result = RegOpenKeyExW(
                    HKEY_CURRENT_USER,
                    &protocol_key,
                    0,
                    KEY_READ,
                    &mut key_handle,
                );
                
                if result == ERROR_SUCCESS {
                    // Key exists, check if it points to Firefox
                    let mut buffer = [0u16; 1024];
                    let mut buffer_size = (buffer.len() * 2) as u32;
                    let mut value_type = 0;
                    
                    let result = RegGetValueW(
                        HKEY_CURRENT_USER,
                        &protocol_key,
                        &HSTRING::from(""),
                        RRF_RT_REG_SZ,
                        Some(&mut value_type),
                        buffer.as_mut_ptr() as *mut _,
                        &mut buffer_size,
                    );
                    
                    if result == ERROR_SUCCESS {
                        let command = String::from_utf16_lossy(&buffer[..(buffer_size / 2) as usize]);
                        return Ok(command.contains("firefox") || command.contains("Firefox"));
                    }
                }
                
                Ok(false)
            }
        }
        #[cfg(not(target_os = "windows"))]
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
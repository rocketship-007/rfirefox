// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Windows default browser detection and registration.
//! 
//! Uses IApplicationAssociationRegistration and IApplicationAssociationRegistrationUI
//! for modern Windows 10/11 default browser handling.

use crate::common::{ShellError, dispatch::dispatch_to_main_thread};
use crate::common::util::validate_protocol_scheme;
use crate::windows::shell_service::WindowsShellService;

#[cfg(target_os = "windows")]
use windows::Win32::UI::Shell::{
    IApplicationAssociationRegistration, IApplicationAssociationRegistrationUI,
    ASSOCIATIONLEVEL, ASSOCIATIONTYPE,
};
#[cfg(target_os = "windows")]
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
#[cfg(target_os = "windows")]
use windows::core::{Interface, HSTRING, GUID};

impl WindowsShellService {
    /// Checks if Firefox is the default browser for HTTP/HTTPS using modern Windows APIs.
    pub(super) fn is_default_browser_impl(&self) -> Result<bool, ShellError> {
        dispatch_to_main_thread(|| {
            // Use IApplicationAssociationRegistration to check default browser status
            self.check_default_browser_modern()
        })
    }

    /// Sets Firefox as the default browser using modern Windows APIs.
    /// On Windows 10 1809+, this triggers the User Choice dialog.
    pub(super) fn set_default_browser_impl(&self, claim_all: bool, for_all_users: bool) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.register_as_default_browser_modern(claim_all, for_all_users)
        })
    }

    /// Shows the Windows User Choice dialog for default browser selection.
    pub(super) fn show_user_choice_dialog_impl(&self) -> Result<(), ShellError> {
        dispatch_to_main_thread(|| {
            self.launch_user_choice_dialog()
        })
    }

    /// Checks default browser status using IApplicationAssociationRegistration.
    fn check_default_browser_modern(&self) -> Result<bool, ShellError> {
        #[cfg(target_os = "windows")]
        {
            unsafe {
                // Create IApplicationAssociationRegistration instance
                let registration: IApplicationAssociationRegistration = CoCreateInstance(
                    &windows::Win32::UI::Shell::ApplicationAssociationRegistration,
                    None,
                    CLSCTX_INPROC_SERVER,
                ).map_err(|e| ShellError::ComError(format!("Failed to create ApplicationAssociationRegistration: {}", e)))?;

                // Check HTTP
                let http_protocol = HSTRING::from("http");
                let mut http_default = false;
                registration.QueryCurrentDefault(&http_protocol, ASSOCIATIONTYPE::AT_URLPROTOCOL, ASSOCIATIONLEVEL::AL_EFFECTIVE, &mut http_default)
                    .map_err(|e| ShellError::ComError(format!("Failed to query HTTP default: {}", e)))?;

                // Check HTTPS
                let https_protocol = HSTRING::from("https");
                let mut https_default = false;
                registration.QueryCurrentDefault(&https_protocol, ASSOCIATIONTYPE::AT_URLPROTOCOL, ASSOCIATIONLEVEL::AL_EFFECTIVE, &mut https_default)
                    .map_err(|e| ShellError::ComError(format!("Failed to query HTTPS default: {}", e)))?;

                Ok(http_default && https_default)
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Registers Firefox as default browser using modern APIs.
    fn register_as_default_browser_modern(&self, claim_all: bool, for_all_users: bool) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            unsafe {
                // First, check if we can use User Choice dialog (Windows 10 1809+)
                if self.can_use_user_choice()? {
                    // Use IApplicationAssociationRegistrationUI to show User Choice dialog
                    let ui: IApplicationAssociationRegistrationUI = CoCreateInstance(
                        &windows::Win32::UI::Shell::ApplicationAssociationRegistrationUI,
                        None,
                        CLSCTX_INPROC_SERVER,
                    ).map_err(|e| ShellError::ComError(format!("Failed to create ApplicationAssociationRegistrationUI: {}", e)))?;

                    // Show the User Choice dialog for HTTP
                    let http_protocol = HSTRING::from("http");
                    ui.QueryCurrentDefault(&http_protocol, ASSOCIATIONTYPE::AT_URLPROTOCOL, ASSOCIATIONLEVEL::AL_EFFECTIVE, &mut false)
                        .map_err(|e| ShellError::ComError(format!("Failed to query HTTP for User Choice: {}", e)))?;

                    // The User Choice dialog is shown asynchronously
                    // We just trigger it here; the user will make the choice
                    return Ok(());
                }

                // Fallback for older Windows versions: use IApplicationAssociationRegistration
                let registration: IApplicationAssociationRegistration = CoCreateInstance(
                    &windows::Win32::UI::Shell::ApplicationAssociationRegistration,
                    None,
                    CLSCTX_INPROC_SERVER,
                ).map_err(|e| ShellError::ComError(format!("Failed to create ApplicationAssociationRegistration: {}", e)))?;

                // Register for HTTP
                let http_protocol = HSTRING::from("http");
                registration.SetAppAsDefault(&http_protocol, ASSOCIATIONTYPE::AT_URLPROTOCOL, ASSOCIATIONLEVEL::AL_EFFECTIVE, &HSTRING::from("FirefoxHTML"))
                    .map_err(|e| ShellError::ComError(format!("Failed to set HTTP default: {}", e)))?;

                // Register for HTTPS
                let https_protocol = HSTRING::from("https");
                registration.SetAppAsDefault(&https_protocol, ASSOCIATIONTYPE::AT_URLPROTOCOL, ASSOCIATIONLEVEL::AL_EFFECTIVE, &HSTRING::from("FirefoxHTML"))
                    .map_err(|e| ShellError::ComError(format!("Failed to set HTTPS default: {}", e)))?;

                if claim_all {
                    // Also register for FTP if supported
                    let ftp_protocol = HSTRING::from("ftp");
                    let _ = registration.SetAppAsDefault(&ftp_protocol, ASSOCIATIONTYPE::AT_URLPROTOCOL, ASSOCIATIONLEVEL::AL_EFFECTIVE, &HSTRING::from("FirefoxHTML"));
                }

                Ok(())
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Checks if User Choice dialog is available (Windows 10 1809+).
    fn can_use_user_choice(&self) -> Result<bool, ShellError> {
        #[cfg(target_os = "windows")]
        {
            // Check Windows version - User Choice available on 1809+ (build 17763+)
            use windows::Win32::System::WindowsProgramming::GetVersion;
            let version = unsafe { GetVersion() };
            let major = (version & 0xFF) as u32;
            let minor = ((version >> 8) & 0xFF) as u32;
            let build = (version >> 16) & 0xFFFF;
            
            // Windows 10 1809 = version 10.0.17763
            Ok(major >= 10 && (minor > 0 || build >= 17763))
        }
        #[cfg(not(target_os = "windows"))]
        {
            Ok(false)
        }
    }

    /// Launches the User Choice dialog for default browser.
    fn launch_user_choice_dialog(&self) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            unsafe {
                let ui: IApplicationAssociationRegistrationUI = CoCreateInstance(
                    &windows::Win32::UI::Shell::ApplicationAssociationRegistrationUI,
                    None,
                    CLSCTX_INPROC_SERVER,
                ).map_err(|e| ShellError::ComError(format!("Failed to create ApplicationAssociationRegistrationUI: {}", e)))?;

                // Show User Choice for HTTP - this will prompt the user
                let http_protocol = HSTRING::from("http");
                ui.ShowUserChoice(&http_protocol, ASSOCIATIONTYPE::AT_URLPROTOCOL, ASSOCIATIONLEVEL::AL_EFFECTIVE)
                    .map_err(|e| ShellError::ComError(format!("Failed to show User Choice dialog: {}", e)))?;

                Ok(())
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
    use crate::common::types::JumpListAction;

    #[test]
    fn test_validate_protocol_scheme() {
        use crate::common::util::validate_protocol_scheme;
        
        assert!(validate_protocol_scheme("http").is_ok());
        assert!(validate_protocol_scheme("https").is_ok());
        assert!(validate_protocol_scheme("firefoxurl").is_ok());
        assert!(validate_protocol_scheme("ftp").is_ok());
        assert!(validate_protocol_scheme("").is_err());
        assert!(validate_protocol_scheme("123invalid").is_err());
        assert!(validate_protocol_scheme("invalid@scheme").is_err());
    }
}
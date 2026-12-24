// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Linux/GNOME implementation of the shell service.
//! Implements PlatformShellService trait and nsIGNOMEShellService interface.
//! Phase 1: Uses FFI to existing C++ nsGNOMEShellDBusHelper.

use crate::common::{
    PlatformShellService, ShellError, types::{
        JumpListItem, DockMenuItem, DesktopAction, ProtocolRegistration,
    },
};

/// Linux/GNOME shell service implementation.
/// Phase 1: Uses FFI to C++ nsGNOMEShellDBusHelper.
/// Phase 2: Will use pure Rust zbus crate.
pub struct GNOMEShellService {
    /// FFI pointer to C++ helper (Phase 1)
    pub dbus_helper: *mut std::ffi::c_void, // Opaque pointer to nsGNOMEShellDBusHelper
    /// Path to firefox.desktop file
    pub desktop_file_path: std::path::PathBuf,
}

impl GNOMEShellService {
    pub fn new() -> Self {
        Self {
            dbus_helper: std::ptr::null_mut(),
            desktop_file_path: std::path::PathBuf::new(),
        }
    }

    // Private helper methods
    
    fn get_application_path_inner(&self) -> Result<std::path::PathBuf, ShellError> {
        // In a real implementation, this would use gio or xdg-utils
        Err(ShellError::PlatformError("GetApplicationPath not yet implemented".to_string()))
    }
}

impl PlatformShellService for GNOMEShellService {
    fn platform_name(&self) -> &'static str {
        "linux"
    }

    fn initialize(&mut self) -> Result<(), ShellError> {
        // Initialize FFI bridge to C++ helper
        // self.dbus_helper = unsafe { crate::ffi::gnome_dbus::create_dbus_helper() };
        Ok(())
    }

    fn is_default_browser(&self) -> Result<bool, ShellError> {
        self.is_default_browser_impl()
    }

    fn set_default_browser(&self, claim_all: bool, for_all_users: bool) -> Result<(), ShellError> {
        self.set_default_browser_impl(claim_all, for_all_users)
    }

    fn register_protocol_handlers(&self) -> Result<(), ShellError> {
        self.register_protocol_handlers_impl()
    }

    fn unregister_protocol_handlers(&self) -> Result<(), ShellError> {
        self.unregister_protocol_handlers_impl()
    }

    fn open_url(&self, url: &str) -> Result<(), ShellError> {
        self.open_url_impl(url)
    }

    fn get_application_path(&self) -> Result<std::path::PathBuf, ShellError> {
        self.get_application_path_inner()
    }

    // Linux/GNOME-specific methods
    
    fn update_desktop_actions(&self, actions: Vec<DesktopAction>) -> Result<(), ShellError> {
        self.update_desktop_actions_impl(actions)
    }

    fn get_desktop_file_path(&self) -> Result<std::path::PathBuf, ShellError> {
        self.get_desktop_file_path_impl()
    }
}

/// Factory for creating GNOMEShellService instances.
pub struct GNOMEShellServiceFactory;

impl crate::common::PlatformShellServiceFactory for GNOMEShellServiceFactory {
    fn create(&self) -> Box<dyn PlatformShellService> {
        Box::new(GNOMEShellService::new())
    }
    
    fn platform_name(&self) -> &'static str {
        "linux"
    }
}

// XPCOM method implementations for nsIGNOMEShellService
impl GNOMEShellService {
    /// Implements nsIGNOMEShellService::isDefaultBrowser
    pub fn is_default_browser_for_scheme(&self, scheme: String) -> Result<bool, ShellError> {
        // Delegate to is_default_browser which checks http/https
        self.is_default_browser_impl()
    }

    /// Implements nsIGNOMEShellService::setDefaultBrowser
    pub fn set_default_browser_for_scheme(&self, claim_all: bool) -> Result<(), ShellError> {
        self.set_default_browser_impl(claim_all, false)
    }

    /// Implements nsIGNOMEShellService::updateDesktopActions
    pub fn update_desktop_actions_xpcom(&self, actions: Vec<String>) -> Result<(), ShellError> {
        let desktop_actions: Vec<DesktopAction> = actions.into_iter().enumerate().map(|(i, name)| {
            DesktopAction {
                id: format!("action-{}", i),
                name,
                exec: format!("firefox --action-{} %u", i),
                icon: Some("firefox".to_string()),
            }
        }).collect();
        
        self.update_desktop_actions_impl(desktop_actions)
    }

    /// Implements nsIGNOMEShellService::registerCustomProtocol
    pub fn register_custom_protocol_xpcom(&self, protocol: String, description: String) -> Result<(), ShellError> {
        let registration = ProtocolRegistration {
            protocol,
            command: String::new(), // Will be generated
            description,
            icon: None,
            scope: crate::common::types::RegistrationScope::User,
        };
        self.register_custom_protocol_impl(registration)
    }

    /// Implements nsIGNOMEShellService::unregisterCustomProtocol
    pub fn unregister_custom_protocol_xpcom(&self, protocol: String) -> Result<(), ShellError> {
        self.unregister_custom_protocol_impl(&protocol)
    }

    /// Implements nsIGNOMEShellService::isProtocolRegistered
    pub fn is_protocol_registered_xpcom(&self, protocol: String) -> Result<bool, ShellError> {
        self.is_protocol_registered_impl(&protocol)
    }

    /// Implements nsIGNOMEShellService::openURL
    pub fn open_url_xpcom(&self, url: String) -> Result<(), ShellError> {
        self.open_url_impl(&url)
    }

    /// Implements nsIGNOMEShellService::getDesktopFilePath
    pub fn get_desktop_file_path_xpcom(&self) -> Result<String, ShellError> {
        self.get_desktop_file_path_impl()
            .map(|p| p.to_string_lossy().to_string())
    }

    /// Implements nsIGNOMEShellService::getGSettingsString
    pub fn get_gsettings_string(&self, scheme: String, key: String) -> Result<String, ShellError> {
        // Phase 1: FFI to C++ helper
        Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
    }

    /// Implements nsIGNOMEShellService::setGSettingsString
    pub fn set_gsettings_string(&self, scheme: String, key: String, value: String) -> Result<(), ShellError> {
        // Phase 1: FFI to C++ helper
        Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
    }

    /// Implements nsIGNOMEShellService::getArgv0
    pub fn get_argv0(&self) -> Result<String, ShellError> {
        // Phase 1: FFI to C++ helper
        Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
    }

    /// Implements nsIGNOMEShellService::getGlibPrgname
    pub fn get_glib_prgname(&self) -> Result<String, ShellError> {
        // Phase 1: FFI to C++ helper
        Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
    }

    /// Implements nsIGNOMEShellService::getDesktopEntryStatus
    pub fn get_desktop_entry_status(&self, entry_id: String) -> Result<u8, ShellError> {
        // Phase 1: FFI to C++ helper
        Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
    }

    /// Implements nsIGNOMEShellService::requestInstallDynamicLauncher
    pub fn request_install_dynamic_launcher(&self, entry_id: String) -> Result<(), ShellError> {
        // Phase 1: FFI to C++ helper
        Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
    }

    /// Implements nsIGNOMEShellService::requestUninstallDynamicLauncher
    pub fn request_uninstall_dynamic_launcher(&self, entry_id: String) -> Result<(), ShellError> {
        // Phase 1: FFI to C++ helper
        Err(ShellError::PlatformError("FFI not yet implemented".to_string()))
    }
}

// Re-export the default_browser, desktop_actions, and protocol_handler modules
mod default_browser;
mod desktop_actions;
mod protocol_handler;

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_gnome_shell_service_creation() {
        let service = GNOMEShellService::new();
        assert!(service.dbus_helper.is_null());
    }
}
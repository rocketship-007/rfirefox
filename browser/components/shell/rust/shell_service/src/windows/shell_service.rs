// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Windows implementation of the shell service.
//! Implements PlatformShellService trait and nsIWindowsShellService interface.

use crate::common::{
    PlatformShellService, ShellError, types::{
        JumpListItem, DockMenuItem, DesktopAction, ProtocolRegistration,
    },
};
use crate::common::util::generate_protocol_command;

/// Windows shell service implementation using WinRT/COM APIs.
pub struct WindowsShellService {
    /// AppUserModelID for Windows shell integration
    pub app_user_model_id: String,
    /// Jump List COM object
    pub jump_list: Option<()>, // Placeholder for ICustomDestinationList
}

impl WindowsShellService {
    pub fn new() -> Self {
        Self {
            app_user_model_id: "Mozilla.Firefox".to_string(),
            jump_list: None,
        }
    }

    // Private helper methods
    
    fn get_application_path_inner(&self) -> Result<std::path::PathBuf, ShellError> {
        // In a real implementation, this would use mozilla::GetInstallDirectory
        // or the equivalent C++ method
        Err(ShellError::PlatformError("GetApplicationPath not yet implemented".to_string()))
    }
}

impl PlatformShellService for WindowsShellService {
    fn platform_name(&self) -> &'static str {
        "windows"
    }

    fn initialize(&mut self) -> Result<(), ShellError> {
        // Set AppUserModelID for Jump List support
        self.set_app_user_model_id_impl(&self.app_user_model_id)?;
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
        // Delegate to protocol handler for opening URLs
        crate::windows::protocol_handler::WindowsShellService::open_url_impl(self, url)
    }

    fn get_application_path(&self) -> Result<std::path::PathBuf, ShellError> {
        self.get_application_path_inner()
    }

    // Windows-specific methods
    
    fn show_user_choice_dialog(&self) -> Result<(), ShellError> {
        self.show_user_choice_dialog_impl()
    }

    fn update_jump_list(&self, items: Vec<JumpListItem>) -> Result<(), ShellError> {
        self.update_jump_list_impl(items)
    }

    fn set_app_user_model_id(&self, id: &str) -> Result<(), ShellError> {
        self.set_app_user_model_id_impl(id)
    }

    fn register_custom_protocol(&self, registration: ProtocolRegistration) -> Result<(), ShellError> {
        self.register_custom_protocol_impl(registration)
    }

    fn unregister_custom_protocol(&self, protocol: &str) -> Result<(), ShellError> {
        self.unregister_custom_protocol_impl(protocol)
    }

    fn is_protocol_registered(&self, protocol: &str) -> Result<bool, ShellError> {
        self.is_protocol_registered_impl(protocol)
    }
}

/// Factory for creating WindowsShellService instances.
pub struct WindowsShellServiceFactory;

impl crate::common::PlatformShellServiceFactory for WindowsShellServiceFactory {
    fn create(&self) -> Box<dyn PlatformShellService> {
        Box::new(WindowsShellService::new())
    }
    
    fn platform_name(&self) -> &'static str {
        "windows"
    }
}

// XPCOM method implementations for nsIWindowsShellService
impl WindowsShellService {
    /// Implements nsIWindowsShellService::isDefaultBrowserUserChoice
    pub fn is_default_browser_user_choice(&self) -> Result<bool, ShellError> {
        self.is_default_browser_impl()
    }

    /// Implements nsIWindowsShellService::showDefaultBrowserDialog
    pub fn show_default_browser_dialog(&self) -> Result<(), ShellError> {
        self.show_user_choice_dialog_impl()
    }

    /// Implements nsIWindowsShellService::setDefaultBrowserModern
    pub fn set_default_browser_modern(&self, claim_all: bool) -> Result<(), ShellError> {
        self.set_default_browser_impl(claim_all, false)
    }

    /// Implements nsIWindowsShellService::updateJumpList
    pub fn update_jump_list_xpcom(&self, tasks: Vec<String>) -> Result<(), ShellError> {
        let items: Vec<JumpListItem> = tasks.into_iter().enumerate().map(|(i, title)| {
            JumpListItem {
                title,
                action: match i {
                    0 => crate::common::types::JumpListAction::NewWindow,
                    1 => crate::common::types::JumpListAction::NewPrivateWindow,
                    _ => crate::common::types::JumpListAction::Custom("".to_string()),
                },
                arguments: None,
                icon_path: None,
                is_separator: false,
            }
        }).collect();
        
        self.update_jump_list_impl(items)
    }

    /// Implements nsIWindowsShellService::registerCustomProtocol
    pub fn register_custom_protocol_xpcom(&self, protocol: String, description: String, icon_path: String) -> Result<(), ShellError> {
        let registration = ProtocolRegistration {
            protocol,
            command: String::new(), // Will be generated
            description,
            icon: if icon_path.is_empty() { None } else { Some(std::path::PathBuf::from(icon_path)) },
            scope: crate::common::types::RegistrationScope::User,
        };
        self.register_custom_protocol_impl(registration)
    }

    /// Implements nsIWindowsShellService::unregisterCustomProtocol
    pub fn unregister_custom_protocol_xpcom(&self, protocol: String) -> Result<(), ShellError> {
        self.unregister_custom_protocol_impl(&protocol)
    }

    /// Implements nsIWindowsShellService::isProtocolRegistered
    pub fn is_protocol_registered_xpcom(&self, protocol: String) -> Result<bool, ShellError> {
        self.is_protocol_registered_impl(&protocol)
    }

    /// Implements nsIWindowsShellService::setAppUserModelID
    pub fn set_app_user_model_id_xpcom(&self, id: String) -> Result<(), ShellError> {
        self.set_app_user_model_id_impl(&id)
    }
}

// Re-export the default_browser, jump_list, and protocol_handler modules
mod default_browser;
mod jump_list;
mod protocol_handler;

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_windows_shell_service_creation() {
        let service = WindowsShellService::new();
        assert_eq!(service.app_user_model_id, "Mozilla.Firefox");
    }
}
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Platform abstraction traits for the shell service.

use crate::common::types::{
    DesktopAction, DockMenuItem, JumpListItem, ProtocolRegistration,
};
use crate::common::error::ShellError;

/// Platform-agnostic shell service trait.
/// Each platform (Windows, macOS, Linux/GNOME) implements this trait.
pub trait PlatformShellService: Send + Sync {
    /// Returns the platform identifier for logging/telemetry.
    fn platform_name(&self) -> &'static str;

    /// Initializes the platform-specific service.
    /// Called once during component initialization.
    fn initialize(&mut self) -> Result<(), ShellError>;

    /// Checks if Firefox is the default browser for web protocols (HTTP/HTTPS).
    fn is_default_browser(&self) -> Result<bool, ShellError>;

    /// Sets Firefox as the default browser.
    ///
    /// # Arguments
    /// * `claim_all` - Whether to claim all supported protocols
    /// * `for_all_users` - Whether to set system-wide (requires elevation on Windows)
    fn set_default_browser(&self, claim_all: bool, for_all_users: bool) -> Result<(), ShellError>;

    /// Registers Firefox as handler for standard web protocols.
    fn register_protocol_handlers(&self) -> Result<(), ShellError>;

    /// Unregisters Firefox as handler for standard web protocols.
    /// Note: OS handles http/https unregistration when another browser becomes default.
    /// This method is for custom protocol cleanup.
    fn unregister_protocol_handlers(&self) -> Result<(), ShellError>;

    /// Opens a URL in Firefox.
    fn open_url(&self, url: &str) -> Result<(), ShellError>;

    /// Gets the path to the Firefox executable.
    fn get_application_path(&self) -> Result<std::path::PathBuf, ShellError>;

    // Platform-specific methods (return UnsupportedOperation on other platforms)

    /// Windows: Shows the User Choice dialog for default browser.
    fn show_user_choice_dialog(&self) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// Windows: Updates the Jump List.
    fn update_jump_list(&self, items: Vec<JumpListItem>) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// Windows: Sets the AppUserModelID.
    fn set_app_user_model_id(&self, id: &str) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// Windows: Registers a custom protocol.
    fn register_custom_protocol(&self, registration: ProtocolRegistration) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// Windows: Unregisters a custom protocol.
    fn unregister_custom_protocol(&self, protocol: &str) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// Windows: Checks if a protocol is registered.
    fn is_protocol_registered(&self, protocol: &str) -> Result<bool, ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// macOS: Updates the Dock menu.
    fn update_dock_menu(&self, items: Vec<DockMenuItem>) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// macOS: Sets the Dock badge.
    fn set_dock_badge(&self, label: &str) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// Linux/GNOME: Updates desktop entry actions.
    fn update_desktop_actions(&self, actions: Vec<DesktopAction>) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    /// Linux/GNOME: Gets the desktop file path.
    fn get_desktop_file_path(&self) -> Result<std::path::PathBuf, ShellError> {
        Err(ShellError::UnsupportedOperation)
    }
}

/// Factory trait for creating platform-specific implementations.
pub trait PlatformShellServiceFactory: Send + Sync {
    fn create(&self) -> Box<dyn PlatformShellService>;
    fn platform_name(&self) -> &'static str;
}

/// Platform detection and factory selection.
pub fn create_platform_service() -> Box<dyn PlatformShellService> {
    #[cfg(target_os = "windows")]
    {
        crate::windows::WindowsShellServiceFactory.create()
    }
    #[cfg(target_os = "macos")]
    {
        crate::macos::MacOSShellServiceFactory.create()
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::GNOMEShellServiceFactory.create()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        compile_error!("Unsupported platform for shell service");
    }
}
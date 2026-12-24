// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Linux/GNOME desktop entry actions implementation.
//! 
//! Generates .desktop file Actions entries for application menu integration.

use crate::common::{ShellError, types::DesktopAction, dispatch::dispatch_to_main_thread};
use crate::linux::shell_service::GNOMEShellService;

impl GNOMEShellService {
    /// Updates desktop entry actions (shown in application menu/launcher).
    /// Note: Desktop actions are static at install time; this regenerates the .desktop file.
    pub(super) fn update_desktop_actions_impl(&self, actions: Vec<DesktopAction>) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.generate_desktop_file_actions(actions)
        })
    }

    /// Gets the path to the Firefox .desktop file.
    pub(super) fn get_desktop_file_path_impl(&self) -> Result<std::path::PathBuf, ShellError> {
        dispatch_to_main_thread(|| {
            self.get_desktop_file_path_inner()
        })
    }

    /// Generates .desktop file with Actions entries.
    fn generate_desktop_file_actions(&self, actions: Vec<DesktopAction>) -> Result<(), ShellError> {
        #[cfg(target_os = "linux")]
        {
            // Phase 1: Use FFI to C++ helper
            // Phase 2: Direct file manipulation or zbus
            Err(ShellError::PlatformError("Desktop actions generation not yet implemented".to_string()))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Gets the path to the Firefox .desktop file.
    fn get_desktop_file_path_inner(&self) -> Result<std::path::PathBuf, ShellError> {
        #[cfg(target_os = "linux")]
        {
            // Standard locations for .desktop files
            let paths = [
                "/usr/share/applications/firefox.desktop",
                "/usr/local/share/applications/firefox.desktop",
                "~/.local/share/applications/firefox.desktop",
            ];
            
            for path in paths {
                let expanded = shellexpand::tilde(path).to_string();
                let path_buf = std::path::PathBuf::from(expanded);
                if path_buf.exists() {
                    return Ok(path_buf);
                }
            }
            
            Err(ShellError::PlatformError("Firefox .desktop file not found".to_string()))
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
    use crate::common::types::DesktopAction;

    #[test]
    fn test_desktop_action_creation() {
        let action = DesktopAction {
            id: "new-window".to_string(),
            name: "New Window".to_string(),
            exec: "firefox --new-window %u".to_string(),
            icon: Some("firefox".to_string()),
        };
        
        assert_eq!(action.id, "new-window");
        assert_eq!(action.name, "New Window");
        assert!(action.exec.contains("firefox"));
    }
}
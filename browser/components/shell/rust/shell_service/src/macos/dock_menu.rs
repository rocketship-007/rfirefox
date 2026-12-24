// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! macOS Dock menu and badge implementation.
//! 
//! Uses NSDockTile and NSMenu for Dock integration.

use crate::common::{ShellError, types::DockMenuItem};
use crate::macos::shell_service::MacOSShellService;

impl MacOSShellService {
    /// Creates and sets the Dock menu.
    pub(super) fn set_dock_menu(&self, items: Vec<DockMenuItem>) -> Result<(), ShellError> {
        // This requires AppKit (NSMenu, NSDockTile) which isn't in the vendor directory
        // Use dynamic Objective-C runtime calls
        Err(ShellError::UnsupportedOperation)
    }

    /// Sets the Dock badge label (e.g., unread count).
    pub(super) fn set_dock_badge_inner(&self, label: &str) -> Result<(), ShellError> {
        // Requires AppKit (NSDockTile)
        Err(ShellError::UnsupportedOperation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::types::{DockMenuItem, DockMenuAction};

    #[test]
    fn test_dock_menu_item_creation() {
        let item = DockMenuItem {
            title: "New Window".to_string(),
            action: DockMenuAction::NewWindow,
            key_equivalent: Some("n".to_string()),
            enabled: true,
            is_separator: false,
        };
        
        assert_eq!(item.title, "New Window");
        assert_eq!(item.action, DockMenuAction::NewWindow);
        assert_eq!(item.key_equiv, Some("n".to_string()));
        assert!(item.enabled);
        assert!(!item.is_separator);
    }
}
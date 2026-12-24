// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

// Common types shared across platform implementations

use std::path::PathBuf;

/// Jump List item for Windows
#[derive(Debug, Clone, PartialEq)]
pub struct JumpListItem {
    pub title: String,
    pub action: JumpListAction,
    pub arguments: Option<String>,
    pub icon_path: Option<PathBuf>,
    pub is_separator: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JumpListAction {
    NewWindow,
    NewPrivateWindow,
    Preferences,
    Custom(String),
}

/// Dock menu item for macOS
#[derive(Debug, Clone, PartialEq)]
pub struct DockMenuItem {
    pub title: String,
    pub action: DockMenuAction,
    pub key_equivalent: Option<String>,
    pub enabled: bool,
    pub is_separator: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockMenuAction {
    NewWindow,
    NewPrivateWindow,
    Preferences,
    Quit,
    Custom(String),
}

/// Desktop entry action for Linux/GNOME
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopAction {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub icon: Option<String>,
}

/// Protocol registration details
#[derive(Debug, Clone, PartialEq)]
pub struct ProtocolRegistration {
    pub protocol: String,
    pub command: String,
    pub description: String,
    pub icon: Option<PathBuf>,
    pub scope: RegistrationScope,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationScope {
    User,
    Machine,
}
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! macOS implementation of the shell service.
//! Implements PlatformShellService trait and nsIMacShellService interface.
//! Uses objc2 runtime to dynamically access AppKit classes (since objc2-app-kit is not in-tree).

pub mod shell_service;
pub mod default_browser;
pub mod dock_menu;
pub mod protocol_handler;
pub mod ffi_bridge;

pub use shell_service::{MacOSShellService, MacOSShellServiceFactory};
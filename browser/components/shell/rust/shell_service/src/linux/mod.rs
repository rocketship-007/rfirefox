// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Linux/GNOME implementation of the shell service.
//! Implements PlatformShellService trait and nsIGNOMEShellService interface.
//! Phase 1: Uses FFI to existing C++ nsGNOMEShellDBusHelper.

pub mod shell_service;
pub mod default_browser;
pub mod desktop_actions;
pub mod protocol_handler;

pub use shell_service::{GNOMEShellService, GNOMEShellServiceFactory};
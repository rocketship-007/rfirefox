// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Windows shell service implementation.
//! 
//! Provides Windows-specific implementations for:
//! - Default browser detection/registration (IApplicationAssociationRegistration)
//! - User Choice dialog (IApplicationAssociationRegistrationUI)
//! - Jump Lists (ICustomDestinationList)
//! - Protocol handler registration (Registry)
//! - AppUserModelID management

pub mod shell_service;
pub mod default_browser;
pub mod jump_list;
pub mod protocol_handler;

pub use shell_service::{WindowsShellService, WindowsShellServiceFactory};
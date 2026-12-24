// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Common types, traits, and utilities for the shell service.

pub mod traits;
pub mod error;
pub mod types;
pub mod util;
pub mod dispatch;

pub use traits::{PlatformShellService, PlatformShellServiceFactory, create_platform_service};
pub use error::{ShellError};
pub use types::{JumpListItem, JumpListAction, DockMenuItem, DockMenuAction, DesktopAction, ProtocolRegistration, RegistrationScope};
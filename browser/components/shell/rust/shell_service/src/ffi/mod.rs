// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! FFI (Foreign Function Interface) modules.
//! 
//! Contains platform-specific FFI bridges for interoperability with
//! existing C++ code during the transition period.

#[cfg(target_os = "linux")]
pub mod gnome_dbus;

/// Re-exports for platform-specific FFI usage.
#[cfg(target_os = "linux")]
pub use gnome_dbus::*;
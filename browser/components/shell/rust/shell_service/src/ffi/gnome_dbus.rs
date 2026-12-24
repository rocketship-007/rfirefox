// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! FFI bridge to C++ nsGNOMEShellDBusHelper (Phase 1 transitional).
//! 
//! This module provides unsafe FFI declarations for calling the C++ 
//! nsGNOMEShellDBusHelper from Rust. This is a temporary bridge per EX-004.
//! 
//! Phase 2 will replace this with pure Rust zbus implementation.

use crate::common::ShellError;

/// Opaque pointer to the C++ nsGNOMEShellDBusHelper instance.
type GnomeDBusHelper = *mut std::ffi::c_void;

/// Creates a new nsGNOMEShellDBusHelper instance.
/// Returns an opaque pointer that must be freed with destroy_dbus_helper.
#[no_mangle]
pub unsafe extern "C" fn create_gnome_dbus_helper() -> *mut std::ffi::c_void {
    // This will be implemented by the C++ side
    // For now, return null pointer
    std::ptr::null_mut()
}

/// Destroys the nsGNOMEShellDBusHelper instance.
#[no_mangle]
pub unsafe extern "C" fn destroy_gnome_dbus_helper(helper: *mut std::ffi::c_void) {
    // This will be implemented by the C++ side
    // For now, do nothing
}

/// Checks if Firefox is the default browser for a scheme.
/// Returns 1 for true, 0 for false, -1 for error.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_is_default_for_scheme(
    helper: *mut std::ffi::c_void,
    scheme: *const std::os::raw::c_char,
) -> i32 {
    // FFI to C++ helper
    -1 // Error: not implemented
}

/// Sets Firefox as the default browser for a scheme.
/// Returns 0 for success, negative for error.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_set_default_browser(
    helper: *mut std::ffi::c_void,
    scheme: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Registers a protocol handler.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_register_protocol(
    helper: *mut std::ffi::c_void,
    protocol: *const std::os::raw::c_char,
    command: *const std::os::raw::c_char,
    description: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Unregisters a protocol handler.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_unregister_protocol(
    helper: *mut std::ffi::c_void,
    protocol: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Checks if a protocol is registered.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_is_protocol_registered(
    helper: *mut std::ffi::c_void,
    protocol: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Opens a URL in Firefox.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_open_url(
    helper: *mut std::ffi::c_void,
    url: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Gets a GSettings string value.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_get_gsettings_string(
    helper: *mut std::ffi::c_void,
    scheme: *const std::os::raw::c_char,
    key: *const std::os::raw::c_char,
    out_value: *mut *mut std::os::raw::c_char,
) -> i32 {
    -1
}

/// Sets a GSettings string value.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_set_gsettings_string(
    helper: *mut std::ffi::c_void,
    scheme: *const std::os::raw::c_char,
    key: *const std::os::raw::c_char,
    value: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Gets argv[0] (the command used to start Firefox).
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_get_argv0(
    helper: *mut std::ffi::c_void,
    out_value: *mut *mut std::os::raw::c_char,
) -> i32 {
    -1
}

/// Gets the GLib program name.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_get_glib_prgname(
    helper: *mut std::ffi::c_void,
    out_value: *mut *mut std::os::raw::c_char,
) -> i32 {
    -1
}

/// Gets desktop entry status.
/// Returns 0=ABSENT, 1=INVISIBLE, 2=VISIBLE, -1=ERROR.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_get_desktop_entry_status(
    helper: *mut std::ffi::c_void,
    entry_id: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Requests installation of a dynamic launcher entry.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_request_install_dynamic_launcher(
    helper: *mut std::ffi::c_void,
    entry_id: *const std::os::raw::c_char,
    desktop_entry_content: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Requests uninstallation of a dynamic launcher entry.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_request_uninstall_dynamic_launcher(
    helper: *mut std::ffi::c_void,
    entry_id: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Updates desktop entry actions.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_update_desktop_actions(
    helper: *mut std::ffi::c_void,
    actions_json: *const std::os::raw::c_char,
) -> i32 {
    -1
}

/// Gets the desktop file path.
#[no_mangle]
pub unsafe extern "C" fn gnome_dbus_get_desktop_file_path(
    helper: *mut std::ffi::c_void,
    out_value: *mut *mut std::os::raw::c_char,
) -> i32 {
    -1
}
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! FFI bridge between C++ XPCOM component and Rust ShellService implementation.
//! All functions are `#[no_mangle] extern "C"` and can be called from C++.
//! The C++ component handles all complex type conversions (nsAString, nsACString,
//! nsTArray, Promise) and delegates business logic to these Rust functions.

use crate::macos::shell_service::MacOSShellService;
use crate::common::PlatformShellService;
use std::ffi::c_void;

const NS_OK: u32 = 0;
const NS_ERROR_INVALID_ARG: u32 = 0x80070057;
const NS_ERROR_FAILURE: u32 = 0x80004005;
const NS_ERROR_NOT_AVAILABLE: u32 = 0x80040111;
const NS_ERROR_UNEXPECTED: u32 = 0x8000FFFF;
const NS_ERROR_STRING_CONVERSION: u32 = 0x80460003;

/// Global shell service instance. Initialized once on first use.
static SHELL_SERVICE: std::sync::OnceLock<MacOSShellService> =
    std::sync::OnceLock::new();

fn get_service() -> &'static MacOSShellService {
    SHELL_SERVICE.get_or_init(MacOSShellService::new)
}

fn shell_error_to_nsresult(err: crate::common::ShellError) -> u32 {
    match err {
        crate::common::ShellError::UnsupportedOperation => NS_ERROR_NOT_AVAILABLE,
        crate::common::ShellError::NotInitialized => 0xC1F30001,
        crate::common::ShellError::InvalidArgument(_) => NS_ERROR_INVALID_ARG,
        crate::common::ShellError::PermissionDenied => 0x80520015,
        crate::common::ShellError::IoError(_) => NS_ERROR_FAILURE,
        crate::common::ShellError::ObjCError(_) => NS_ERROR_FAILURE,
        crate::common::ShellError::FfiError(_) => NS_ERROR_UNEXPECTED,
        crate::common::ShellError::PlatformError(_) => NS_ERROR_FAILURE,
        crate::common::ShellError::StringConversionError(_) => NS_ERROR_STRING_CONVERSION,
        crate::common::ShellError::UrlParseError(_) => 0x804B000A,
        _ => NS_ERROR_FAILURE,
    }
}

/// Initialize the shell service. Called once during component construction.
#[no_mangle]
pub extern "C" fn rust_shell_service_init() {
    let _ = get_service();
}

/// IsDefaultBrowser: Check if Firefox is the default browser for http scheme.
#[no_mangle]
pub extern "C" fn rust_is_default_browser(aIsDefaultBrowser: *mut bool) -> u32 {
    if aIsDefaultBrowser.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let service = get_service();
    match service.is_default_browser() {
        Ok(is_default) => {
            unsafe { *aIsDefaultBrowser = is_default; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// SetDefaultBrowser: Register Firefox as the default browser for http/https.
#[no_mangle]
pub extern "C" fn rust_set_default_browser() -> u32 {
    let service = get_service();
    match service.set_default_browser(true, false) {
        Ok(()) => NS_OK,
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// GetApplicationPath: Get the path to the Firefox application bundle.
/// Returns the path as a null-terminated UTF-8 string via out parameter.
/// Caller must free the returned string with rust_string_free.
#[no_mangle]
pub extern "C" fn rust_get_application_path(out_path: *mut *mut i8) -> u32 {
    if out_path.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let service = get_service();
    match service.get_application_path() {
        Ok(path) => {
            let c_string = match std::ffi::CString::new(
                path.to_string_lossy().as_bytes()
            ) {
                Ok(s) => s,
                Err(_) => return NS_ERROR_FAILURE,
            };
            let raw = c_string.into_raw();
            unsafe { *out_path = raw; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// Free a string allocated by rust_get_application_path.
#[no_mangle]
pub extern "C" fn rust_string_free(s: *mut i8) {
    if !s.is_null() {
        unsafe { let _ = std::ffi::CString::from_raw(s); }
    }
}

/// IsDefaultBrowserForScheme: Check if Firefox is the default handler for a scheme.
#[no_mangle]
pub extern "C" fn rust_is_default_browser_for_scheme(
    scheme: *const i8,
    aIsDefault: *mut bool,
) -> u32 {
    if scheme.is_null() || aIsDefault.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let scheme_str = unsafe {
        match std::ffi::CStr::from_ptr(scheme).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return NS_ERROR_STRING_CONVERSION,
        }
    };
    let service = get_service();
    match service.is_default_browser_for_scheme(scheme_str) {
        Ok(is_default) => {
            unsafe { *aIsDefault = is_default; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// SetAsDefaultHandlerFor: Set Firefox as default handler for extension/protocol.
#[no_mangle]
pub extern "C" fn rust_set_as_default_handler_for(
    extOrProtocol: *const i8,
    aResult: *mut bool,
) -> u32 {
    if extOrProtocol.is_null() || aResult.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let ext_str = unsafe {
        match std::ffi::CStr::from_ptr(extOrProtocol).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return NS_ERROR_STRING_CONVERSION,
        }
    };
    let service = get_service();
    match service.set_as_default_handler_for(ext_str) {
        Ok(success) => {
            unsafe { *aResult = success; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// IsDefaultHandlerFor: Check if Firefox is the default handler.
#[no_mangle]
pub extern "C" fn rust_is_default_handler_for(
    extOrProtocol: *const i8,
    aResult: *mut bool,
) -> u32 {
    if extOrProtocol.is_null() || aResult.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let ext_str = unsafe {
        match std::ffi::CStr::from_ptr(extOrProtocol).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return NS_ERROR_STRING_CONVERSION,
        }
    };
    let service = get_service();
    match service.is_default_handler_for(ext_str) {
        Ok(is_default) => {
            unsafe { *aResult = is_default; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// IsDefaultHandlerAWebBrowserFor: Check if default handler is a web browser.
#[no_mangle]
pub extern "C" fn rust_is_default_handler_a_web_browser_for(
    extOrProtocol: *const i8,
    aResult: *mut bool,
) -> u32 {
    if extOrProtocol.is_null() || aResult.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let ext_str = unsafe {
        match std::ffi::CStr::from_ptr(extOrProtocol).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return NS_ERROR_STRING_CONVERSION,
        }
    };
    let service = get_service();
    match service.is_default_handler_a_web_browser_for(ext_str) {
        Ok(is_browser) => {
            unsafe { *aResult = is_browser; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// EnableLaunchOnLogin: Add Firefox to login items.
#[no_mangle]
pub extern "C" fn rust_enable_launch_on_login(aResult: *mut bool) -> u32 {
    if aResult.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let service = get_service();
    match service.enable_launch_on_login() {
        Ok(enabled) => {
            unsafe { *aResult = enabled; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// DisableLaunchOnLogin: Remove Firefox from login items.
#[no_mangle]
pub extern "C" fn rust_disable_launch_on_login(aResult: *mut bool) -> u32 {
    if aResult.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let service = get_service();
    match service.disable_launch_on_login() {
        Ok(enabled) => {
            unsafe { *aResult = enabled; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// GetLaunchOnLoginEnabled: Check if Firefox is in login items.
#[no_mangle]
pub extern "C" fn rust_get_launch_on_login_enabled(aResult: *mut bool) -> u32 {
    if aResult.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let service = get_service();
    match service.get_launch_on_login_enabled() {
        Ok(enabled) => {
            unsafe { *aResult = enabled; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// GetAvailableApplicationsForProtocol: Get available handlers for a protocol.
/// protocol: null-terminated UTF-8 string.
/// result_count: output number of results.
/// result_data: output pointer to array of (displayName, path) string pairs.
/// Each string is null-terminated UTF-8. Pairs are laid out as:
///   [name1\0, path1\0, name2\0, path2\0, ...]
/// Caller must free with rust_applications_free.
#[no_mangle]
pub extern "C" fn rust_get_available_applications_for_protocol(
    protocol: *const i8,
    result_count: *mut u32,
    result_data: *mut *mut *mut i8,
) -> u32 {
    if protocol.is_null() || result_count.is_null() || result_data.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let protocol_str = unsafe {
        match std::ffi::CStr::from_ptr(protocol).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return NS_ERROR_STRING_CONVERSION,
        }
    };
    let service = get_service();
    match service.get_available_applications_for_protocol(protocol_str) {
        Ok(apps) => {
            let mut c_strings: Vec<*mut i8> = Vec::new();
            let mut valid_apps = 0u32;

            for app in &apps {
                if app.len() >= 2 {
                    let name_c = match std::ffi::CString::new(app[0].as_bytes()) {
                        Ok(s) => Some(s.into_raw()),
                        Err(_) => None,
                    };
                    let path_c = match std::ffi::CString::new(app[1].as_bytes()) {
                        Ok(s) => Some(s.into_raw()),
                        Err(_) => None,
                    };
                    match (name_c, path_c) {
                        (Some(n), Some(p)) => {
                            c_strings.push(n);
                            c_strings.push(p);
                            valid_apps += 1;
                        }
                        _ => {
                            if let Some(n) = name_c {
                                unsafe { let _ = std::ffi::CString::from_raw(n); }
                            }
                            if let Some(p) = path_c {
                                unsafe { let _ = std::ffi::CString::from_raw(p); }
                            }
                        }
                    }
                }
            }

            unsafe { *result_count = valid_apps; }

            if valid_apps == 0 {
                unsafe { *result_data = std::ptr::null_mut(); }
                return NS_OK;
            }

            // Leak the Vec to return a raw pointer to C++
            let mut vec = c_strings;
            let ptr = vec.as_mut_ptr();
            let len = vec.len();
            std::mem::forget(vec);
            unsafe { *result_data = ptr; }

            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// Free the result of rust_get_available_applications_for_protocol.
#[no_mangle]
pub extern "C" fn rust_applications_free(result_data: *mut *mut i8, count: u32) {
    if result_data.is_null() {
        return;
    }
    let num_strings = (count as usize) * 2;
    unsafe {
        let mut vec = Vec::from_raw_parts(result_data, num_strings, num_strings);
        for ptr in vec.iter_mut() {
            if !ptr.is_null() {
                let _ = std::ffi::CString::from_raw(*ptr);
            }
        }
        // vec is dropped here, freeing the buffer
    }
}

/// OpenUrl: Open a URL using NSWorkspace.
#[no_mangle]
pub extern "C" fn rust_open_url(url: *const i8) -> u32 {
    if url.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let url_str = unsafe {
        match std::ffi::CStr::from_ptr(url).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return NS_ERROR_STRING_CONVERSION,
        }
    };
    let service = get_service();
    match service.open_url(&url_str) {
        Ok(()) => NS_OK,
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// CanSetAsDefaultHandler: Check if setting default handler is supported.
#[no_mangle]
pub extern "C" fn rust_can_set_as_default_handler(aResult: *mut bool) -> u32 {
    if aResult.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let service = get_service();
    match service.can_set_as_default_handler() {
        Ok(supported) => {
            unsafe { *aResult = supported; }
            NS_OK
        }
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// OpenDesktopPreferences: Open the Desktop preferences pane.
#[no_mangle]
pub extern "C" fn rust_open_desktop_preferences() -> u32 {
    let service = get_service();
    match service.open_desktop_preferences() {
        Ok(()) => NS_OK,
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// OpenSecurityPreferences: Open the Security & Privacy preferences pane.
/// paneId: null-terminated UTF-8 string (e.g. "Privacy_AllFiles").
#[no_mangle]
pub extern "C" fn rust_open_security_preferences(pane_id: *const i8) -> u32 {
    if pane_id.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let pane_id_str = unsafe {
        match std::ffi::CStr::from_ptr(pane_id).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return NS_ERROR_STRING_CONVERSION,
        }
    };
    let service = get_service();
    match service.open_preferences_pane(&pane_id_str) {
        Ok(()) => NS_OK,
        Err(err) => shell_error_to_nsresult(err),
    }
}

/// SetDesktopBackgroundFile: Set the desktop background image.
/// filePath: null-terminated UTF-8 path to the image file.
#[no_mangle]
pub extern "C" fn rust_set_desktop_background_file(file_path: *const i8) -> u32 {
    if file_path.is_null() {
        return NS_ERROR_INVALID_ARG;
    }
    let path_str = unsafe {
        match std::ffi::CStr::from_ptr(file_path).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return NS_ERROR_STRING_CONVERSION,
        }
    };
    let service = get_service();
    match service.set_desktop_background(&path_str) {
        Ok(()) => NS_OK,
        Err(err) => shell_error_to_nsresult(err),
    }
}

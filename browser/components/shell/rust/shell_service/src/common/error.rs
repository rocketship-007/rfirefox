// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Error types for the shell service.

use std::path::PathBuf;
use nserror::nsresult;

/// Shell service errors
#[derive(Debug, thiserror::Error)]
pub enum ShellError {
    #[error("Platform error: {0}")]
    PlatformError(String),

    #[error("Permission denied")]
    PermissionDenied,

    #[error("Service not initialized")]
    NotInitialized,

    #[error("Invalid argument: {0}")]
    InvalidArgument(String),

    #[error("Unsupported operation on this platform")]
    UnsupportedOperation,

    #[error("FFI error: {0}")]
    FfiError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("DBus error: {0}")]
    DBusError(String),

    #[error("COM error: {0}")]
    ComError(String),

    #[error("Objective-C error: {0}")]
    ObjCError(String),

    #[error("URL parsing error: {0}")]
    UrlParseError(#[from] url::ParseError),

    #[error("String conversion error: {0}")]
    StringConversionError(String),
}

impl From<ShellError> for nsresult {
    fn from(err: ShellError) -> Self {
        match err {
            ShellError::PermissionDenied => nsresult(0x80520015), // NS_ERROR_FILE_ACCESS_DENIED
            ShellError::NotInitialized => nsresult(0xC1F30001), // NS_ERROR_NOT_INITIALIZED
            ShellError::InvalidArgument(_) => nsresult(0x80070057), // NS_ERROR_INVALID_ARG
            ShellError::UnsupportedOperation => nsresult(0x80040111), // NS_ERROR_NOT_AVAILABLE
            ShellError::FfiError(_) => nsresult(0x8000FFFF), // NS_ERROR_UNEXPECTED
            ShellError::IoError(_) => nsresult(0x80004005), // NS_ERROR_FAILURE
            ShellError::DBusError(_) => nsresult(0x80004005), // NS_ERROR_FAILURE
            ShellError::ComError(_) => nsresult(0x80004005), // NS_ERROR_FAILURE
            ShellError::ObjCError(_) => nsresult(0x80004005), // NS_ERROR_FAILURE
            ShellError::UrlParseError(_) => nsresult(0x804B000A), // NS_ERROR_MALFORMED_URI
            ShellError::StringConversionError(_) => nsresult(0x80460003), // NS_ERROR_LOSS_OF_SIGNIFICANT_DATA
            ShellError::PlatformError(_) => nsresult(0x80004005), // NS_ERROR_FAILURE
        }
    }
}

/// Conversion from platform-specific errors
#[cfg(target_os = "windows")]
impl From<windows::core::Error> for ShellError {
    fn from(err: windows::core::Error) -> Self {
        ShellError::ComError(err.to_string())
    }
}

// Note: macOS objc2 Exception conversion removed - objc2 0.6.5 doesn't have Exception type
// #[cfg(target_os = "macos")]
// impl From<objc2::Exception> for ShellError {
//     fn from(err: objc2::Exception) -> Self {
//         ShellError::ObjCError(err.to_string())
//     }
// }

// Note: Linux DBus error conversion will be added in Phase 2 when zbus is available
// #[cfg(target_os = "linux")]
// impl From<zbus::Error> for ShellError {
//     fn from(err: zbus::Error) -> Self {
//         ShellError::DBusError(err.to_string())
//     }
// }
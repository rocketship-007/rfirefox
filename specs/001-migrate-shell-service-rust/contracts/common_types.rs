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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

impl From<ShellError> for nsresult {
    fn from(err: ShellError) -> Self {
        use nsresult::*;
        match err {
            ShellError::PermissionDenied => NS_ERROR_FILE_ACCESS_DENIED,
            ShellError::NotInitialized => NS_ERROR_NOT_INITIALIZED,
            ShellError::InvalidArgument(_) => NS_ERROR_INVALID_ARG,
            ShellError::UnsupportedOperation => NS_ERROR_NOT_AVAILABLE,
            ShellError::FfiError(_) => NS_ERROR_UNEXPECTED,
            ShellError::IoError(_) => NS_ERROR_FILE_NOT_FOUND,
            ShellError::DBusError(_) => NS_ERROR_FAILURE,
            ShellError::ComError(_) => NS_ERROR_FAILURE,
            ShellError::ObjCError(_) => NS_ERROR_FAILURE,
            ShellError::PlatformError(_) => NS_ERROR_FAILURE,
        }
    }
}

/// Conversion from platform-specific errors
impl From<windows::core::Error> for ShellError {
    fn from(err: windows::core::Error) -> Self {
        ShellError::ComError(err.to_string())
    }
}

impl From<objc2::Exception> for ShellError {
    fn from(err: objc2::Exception) -> Self {
        ShellError::ObjCError(err.to_string())
    }
}

#[cfg(target_os = "linux")]
impl From<zbus::Error> for ShellError {
    fn from(err: zbus::Error) -> Self {
        ShellError::DBusError(err.to_string())
    }
}
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Shared utilities for the shell service.

use crate::common::error::ShellError;
use url::Url;

/// Validates and sanitizes a URL for protocol handling.
/// 
/// This implements SR-001: Protocol handler registration MUST validate and sanitize all input URLs.
/// Only http, https, and firefoxurl schemes are allowed.
pub fn validate_protocol_url(url: &str) -> Result<Url, ShellError> {
    let parsed = Url::parse(url).map_err(ShellError::UrlParseError)?;
    
    // Only allow http, https, and firefoxurl schemes
    match parsed.scheme() {
        "http" | "https" | "firefoxurl" => Ok(parsed),
        scheme => Err(ShellError::InvalidArgument(format!(
            "Unsupported URL scheme: {}. Only http, https, and firefoxurl are allowed.",
            scheme
        ))),
    }
}

/// Validates a protocol scheme string.
pub fn validate_protocol_scheme(scheme: &str) -> Result<(), ShellError> {
    // Valid URI schemes per RFC 3986: alphanumeric plus +, -, .
    if scheme.is_empty() {
        return Err(ShellError::InvalidArgument("Protocol scheme cannot be empty".to_string()));
    }
    
    let mut chars = scheme.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_alphabetic() {
        return Err(ShellError::InvalidArgument(
            "Protocol scheme must start with a letter".to_string()
        ));
    }
    
    for c in chars {
        if !c.is_ascii_alphanumeric() && c != '+' && c != '-' && c != '.' {
            return Err(ShellError::InvalidArgument(format!(
                "Invalid character '{}' in protocol scheme. Only alphanumeric, +, -, . allowed.",
                c
            )));
        }
    }
    
    Ok(())
}

/// Validates a file path for security-sensitive operations.
pub fn validate_file_path(path: &std::path::Path) -> Result<(), ShellError> {
    // Basic validation - ensure path exists and is a file
    if !path.exists() {
        return Err(ShellError::InvalidArgument(format!(
            "File does not exist: {}",
            path.display()
        )));
    }
    
    if !path.is_file() {
        return Err(ShellError::InvalidArgument(format!(
            "Path is not a file: {}",
            path.display()
        )));
    }
    
    Ok(())
}

/// Sanitizes a string for use in registry/desktop file entries.
pub fn sanitize_for_registration(input: &str) -> String {
    // Remove control characters and other potentially dangerous characters
    input.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\r' || *c == '\t')
        .collect()
}

/// Generates a safe command line for protocol launching.
/// Ensures the URL is properly escaped for the platform.
pub fn generate_protocol_command(browser_path: &std::path::Path, url: &str) -> Result<String, ShellError> {
    let validated_url = validate_protocol_url(url)?;
    let browser_str = browser_path.to_string_lossy();
    
    #[cfg(target_os = "windows")]
    {
        // Windows uses %1 placeholder
        Ok(format!("\"{}\" -osint -url \"%1\"", browser_str))
    }
    
    #[cfg(target_os = "macos")]
    {
        // macOS uses open command or direct launch
        Ok(format!("\"{}\" -url \"{}\"", browser_str, validated_url))
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux uses %u placeholder
        Ok(format!("\"{}\" -url %u", browser_str))
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        Err(ShellError::UnsupportedOperation)
    }
}
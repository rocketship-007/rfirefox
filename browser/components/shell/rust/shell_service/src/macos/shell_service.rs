// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! macOS implementation of the shell service.
//! Implements PlatformShellService trait and nsIMacShellService interface.
//! Uses LaunchServices C API and objc2 runtime for Foundation/AppKit classes.

use crate::common::{
    PlatformShellService, ShellError, types::{
        JumpListItem, DockMenuItem, DesktopAction, ProtocolRegistration,
    },
};
use core_foundation::{
    array::CFArray,
    bundle::CFBundle,
    string::CFString,
    url::CFURL,
    base::TCFType,
};
use core_foundation_sys::{
    array::CFArrayRef,
    bundle::CFBundleRef,
    string::CFStringRef,
    url::{CFURLCopyFileSystemPath, CFURLRef, kCFURLPOSIXPathStyle},
    base::{CFRelease, CFTypeRef},
};
use objc2::{
    rc::Retained,
    runtime::{Class, Bool, Object},
    msg_send,
};
use objc2_foundation::{NSString, NSURL};
use std::ffi::{c_void, CStr};
use std::path::PathBuf;

const K_LS_ROLES_ALL: u32 = 0;
const NO_ERR: i32 = 0;

extern "C" {
    fn LSCopyDefaultHandlerForURLScheme(inScheme: *const c_void) -> *const c_void;
    fn LSSetDefaultHandlerForURLScheme(inScheme: *const c_void, inHandler: *const c_void) -> i32;
    fn LSSetDefaultRoleHandlerForContentType(
        inContentType: *const c_void,
        inRole: u32,
        inHandler: *const c_void,
    ) -> i32;
    fn LSCopyApplicationURLsForURL(inURL: *const c_void, inRoles: u32) -> *const c_void;
    fn CFBundleGetIdentifier(bundle: *const c_void) -> *const c_void;
    fn CFBundleCreate(
        allocator: *mut c_void,
        bundleURL: *const c_void,
    ) -> *const c_void;
    fn LSSharedFileListCreate(
        allocator: *mut c_void,
        domain: *mut c_void,
        options: *mut c_void,
    ) -> *mut c_void;
    fn LSSharedFileListInsertItemURL(
        list: *mut c_void,
        before: *mut c_void,
        title: *mut c_void,
        comment: *mut c_void,
        url: *const c_void,
        options: *mut c_void,
        tag: *mut c_void,
    ) -> *mut c_void;
    fn LSSharedFileListCopySnapshot(list: *mut c_void, options: *mut c_void) -> *const c_void;
    fn LSSharedFileListItemCopyResolvedURL(
        item: *mut c_void,
        options: u32,
        url: *mut *const c_void,
    ) -> i32;
    fn LSSharedFileListItemRemove(list: *mut c_void, item: *mut c_void) -> i32;
}

fn get_firefox_bundle_id() -> Option<String> {
    let bundle = CFBundle::main_bundle();
    let identifier_ptr =
        unsafe { CFBundleGetIdentifier(bundle.as_concrete_TypeRef() as *const c_void) };
    if identifier_ptr.is_null() {
        return None;
    }
    let identifier =
        unsafe { CFString::wrap_under_create_rule(identifier_ptr as CFStringRef) };
    Some(identifier.to_string())
}

fn cf_ptr_to_string(ptr: *const c_void) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let cfstr = unsafe { CFString::wrap_under_create_rule(ptr as CFStringRef) };
    Some(cfstr.to_string())
}

fn cf_str(s: &str) -> *const c_void {
    let cfstr = CFString::new(s);
    let ptr = cfstr.as_concrete_TypeRef() as *const c_void;
    std::mem::forget(cfstr);
    ptr
}

/// macOS shell service implementation using LaunchServices and objc2 runtime.
pub struct MacOSShellService {
    initialized: bool,
}

impl MacOSShellService {
    pub fn new() -> Self {
        Self { initialized: false }
    }

    fn firefox_bundle_id(&self) -> Option<String> {
        get_firefox_bundle_id()
    }

    fn is_default_handler_for_url_scheme(&self, scheme: &str) -> Result<bool, ShellError> {
        let firefox_id = match self.firefox_bundle_id() {
            Some(id) => id,
            None => return Ok(false),
        };

        let default_handler_ptr = unsafe {
            LSCopyDefaultHandlerForURLScheme(cf_str(scheme))
        };

        match cf_ptr_to_string(default_handler_ptr) {
            Some(handler_id) => Ok(handler_id == firefox_id),
            None => Ok(false),
        }
    }

    fn ns_workspace_class() -> Option<&'static Class> {
        Class::get(CStr::from_bytes_with_nul(b"NSWorkspace\0").unwrap())
    }

    fn shared_workspace() -> Option<Retained<Object>> {
        let cls = Self::ns_workspace_class()?;
        unsafe {
            let workspace: *mut Object = msg_send![cls, sharedWorkspace];
            if workspace.is_null() {
                return None;
            }
            Retained::retain(workspace)
        }
    }

    /// Get file system path from a borrowed CFURLRef using CFURLCopyFileSystemPath.
    fn cf_url_to_path(url: *const c_void) -> Option<String> {
        if url.is_null() {
            return None;
        }
        let path_cfstr = unsafe { CFURLCopyFileSystemPath(url as CFURLRef, kCFURLPOSIXPathStyle) };
        if path_cfstr.is_null() {
            return None;
        }
        let path_str = unsafe { CFString::wrap_under_create_rule(path_cfstr as CFStringRef).to_string() };
        if path_str.is_empty() {
            None
        } else {
            Some(path_str)
        }
    }
}

impl PlatformShellService for MacOSShellService {
    fn platform_name(&self) -> &'static str {
        "macos"
    }

    fn initialize(&mut self) -> Result<(), ShellError> {
        self.initialized = true;
        Ok(())
    }

    fn is_default_browser(&self) -> Result<bool, ShellError> {
        self.is_default_handler_for_url_scheme("http")
    }

    fn set_default_browser(&self, _claim_all: bool, _for_all_users: bool) -> Result<(), ShellError> {
        let firefox_id = match self.firefox_bundle_id() {
            Some(id) => id,
            None => {
                return Err(ShellError::PlatformError(
                    "Could not determine Firefox bundle identifier".to_string(),
                ))
            }
        };

        let cf_firefox_id = cf_str(&firefox_id);

        for scheme in ["http", "https"] {
            let cf_scheme = cf_str(scheme);
            let result = unsafe {
                LSSetDefaultHandlerForURLScheme(cf_scheme, cf_firefox_id)
            };
            if result != NO_ERR {
                return Err(ShellError::PlatformError(format!(
                    "Failed to set default handler for scheme {}: OSStatus {}",
                    scheme, result
                )));
            }
        }

        let cf_html_type = cf_str("public.html");
        let result = unsafe {
            LSSetDefaultRoleHandlerForContentType(
                cf_html_type,
                K_LS_ROLES_ALL,
                cf_firefox_id,
            )
        };
        if result != NO_ERR {
            return Err(ShellError::PlatformError(format!(
                "Failed to set default role handler for public.html: OSStatus {}",
                result
            )));
        }

        Ok(())
    }

    fn register_protocol_handlers(&self) -> Result<(), ShellError> {
        Ok(())
    }

    fn unregister_protocol_handlers(&self) -> Result<(), ShellError> {
        Ok(())
    }

    fn open_url(&self, url: &str) -> Result<(), ShellError> {
        let workspace = match Self::shared_workspace() {
            Some(w) => w,
            None => {
                return Err(ShellError::PlatformError(
                    "Could not get shared NSWorkspace".to_string(),
                ))
            }
        };

        let ns_url_str = NSString::from_str(url);
        let ns_url = match NSURL::URLWithString(&ns_url_str) {
            Some(u) => u,
            None => {
                return Err(ShellError::PlatformError(
                    "Failed to create NSURL from string".to_string(),
                ))
            }
        };

        unsafe {
            let result: Bool = msg_send![&*workspace, openURL: &*ns_url];
            if result == Bool::NO {
                return Err(ShellError::PlatformError(
                    "NSWorkspace.openURL returned NO".to_string(),
                ));
            }
        }

        Ok(())
    }

    fn get_application_path(&self) -> Result<std::path::PathBuf, ShellError> {
        let bundle = CFBundle::main_bundle();
        let bundle_url = match bundle.bundle_url() {
            Some(url) => url,
            None => {
                return Err(ShellError::PlatformError(
                    "Could not find Firefox application bundle URL".to_string(),
                ))
            }
        };

        let path = bundle_url
            .get_file_system_path(kCFURLPOSIXPathStyle)
            .to_string();
        if path.is_empty() {
            return Err(ShellError::PlatformError(
                "Could not get file system path from bundle URL".to_string(),
            ));
        }

        Ok(PathBuf::from(path))
    }

    fn update_dock_menu(&self, _items: Vec<DockMenuItem>) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    fn set_dock_badge(&self, _label: &str) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    fn register_custom_protocol(&self, _registration: ProtocolRegistration) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    fn unregister_custom_protocol(&self, _protocol: &str) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }
}

/// Factory for creating MacOSShellService instances.
pub struct MacOSShellServiceFactory;

impl crate::common::PlatformShellServiceFactory for MacOSShellServiceFactory {
    fn create(&self) -> Box<dyn PlatformShellService> {
        Box::new(MacOSShellService::new())
    }

    fn platform_name(&self) -> &'static str {
        "macos"
    }
}

// XPCOM method implementations for nsIMacShellService
impl MacOSShellService {
    pub fn is_default_browser_for_scheme(&self, scheme: String) -> Result<bool, ShellError> {
        self.is_default_handler_for_url_scheme(&scheme)
    }

    pub fn set_default_browser_for_scheme(&self, _claim_all: bool) -> Result<(), ShellError> {
        Ok(())
    }

    pub fn update_dock_menu_xpcom(&self, _items: Vec<String>) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    pub fn set_dock_badge_xpcom(&self, _label: String) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    pub fn register_custom_protocol_xpcom(
        &self,
        _protocol: String,
        _description: String,
    ) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    pub fn unregister_custom_protocol_xpcom(&self, _protocol: String) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    pub fn open_url_xpcom(&self, _url: String) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }

    pub fn get_available_applications_for_protocol(
        &self,
        protocol: String,
    ) -> Result<Vec<Vec<String>>, ShellError> {
        let protocol_url_str = format!("{}://", protocol);
        let ns_url_str = NSString::from_str(&protocol_url_str);
        let ns_url = match NSURL::URLWithString(&ns_url_str) {
            Some(u) => u,
            None => {
                return Err(ShellError::PlatformError(format!(
                    "Failed to create NSURL for protocol {}://",
                    protocol
                )))
            }
        };

        // NSURL is toll-free bridged with CFURLRef - pass as borrowed reference
        let app_urls_ptr = unsafe {
            LSCopyApplicationURLsForURL(
                &*ns_url as *const NSURL as *const c_void,
                K_LS_ROLES_ALL,
            )
        };

        if app_urls_ptr.is_null() {
            return Ok(vec![]);
        }

        // CFArray::wrap_under_create_rule takes ownership (CFRelease on drop)
        // This is correct because LSCopyApplicationURLsForURL returns +1
        let app_urls = unsafe {
            CFArray::<*const c_void>::wrap_under_create_rule(app_urls_ptr as CFArrayRef)
        };
        let mut results = Vec::new();

        for i in 0..app_urls.len() {
            let app_url_ref = match app_urls.get(i as isize) {
                Some(r) => r,
                None => continue,
            };
            // CFArrayGetValueAtIndex returns a borrowed CFURLRef (not +1)
            // Do NOT wrap with wrap_under_create_rule - that would over-release
            let app_url_ptr: *const c_void = *app_url_ref as *const c_void;
            if app_url_ptr.is_null() {
                continue;
            }

            // CFBundleCreate creates a new CFBundleRef (+1) from a borrowed CFURLRef
            let bundle_ref = unsafe { CFBundleCreate(std::ptr::null_mut(), app_url_ptr) };
            if bundle_ref.is_null() {
                continue;
            }
            let app_bundle = unsafe { CFBundle::wrap_under_create_rule(bundle_ref as CFBundleRef) };

            let display_name = app_bundle
                .info_dictionary()
                .find(CFString::new("kCFBundleNameKey"))
                .and_then(|v| v.downcast::<CFString>())
                .map(|s| s.to_string())
                .unwrap_or_default();

            // Get file system path directly from the borrowed CFURLRef
            let app_path = MacOSShellService::cf_url_to_path(app_url_ptr)
                .unwrap_or_default();

            if !display_name.is_empty() && !app_path.is_empty() {
                results.push(vec![display_name, app_path]);
            }
        }

        Ok(results)
    }

    pub fn can_set_as_default_handler(&self) -> Result<bool, ShellError> {
        Ok(true)
    }

    pub fn set_as_default_handler_for(
        &self,
        extension_or_protocol: String,
    ) -> Result<bool, ShellError> {
        let workspace = match Self::shared_workspace() {
            Some(w) => w,
            None => return Ok(false),
        };

        let app_url_path = match CFBundle::main_bundle().bundle_url() {
            Some(url) => url
                .get_file_system_path(kCFURLPOSIXPathStyle)
                .to_string(),
            None => return Ok(false),
        };

        let ns_app_url = match NSURL::URLWithString(&NSString::from_str(&app_url_path)) {
            Some(u) => u,
            None => return Ok(false),
        };

        let result = if extension_or_protocol.starts_with('.') {
            let ext = &extension_or_protocol[1..];
            let ut_type_class = match Class::get(CStr::from_bytes_with_nul(b"UTType\0").unwrap()) {
                Some(c) => c,
                None => return Ok(false),
            };
            let ns_ext = NSString::from_str(ext);
            unsafe {
                let ut_type: *mut Object =
                    msg_send![ut_type_class, typeWithFilenameExtension: &*ns_ext];
                if ut_type.is_null() {
                    return Ok(false);
                }
                let success: Bool = msg_send![&*workspace, setDefaultApplicationAtURL: &*ns_app_url
                    toOpenContentType: &*(ut_type as *mut Object)
                    completionHandler: std::ptr::null_mut::<c_void>()];
                success == Bool::YES
            }
        } else {
            let ns_scheme = NSString::from_str(&extension_or_protocol);
            let ns_scheme_url = match NSURL::URLWithString(&ns_scheme) {
                Some(u) => u,
                None => return Ok(false),
            };
            unsafe {
                let success: Bool = msg_send![&*workspace, setDefaultApplicationAtURL: &*ns_app_url
                    toOpenURLsWithScheme: &*ns_scheme_url
                    completionHandler: std::ptr::null_mut::<c_void>()];
                success == Bool::YES
            }
        };

        Ok(result)
    }

    pub fn is_default_handler_for(
        &self,
        extension_or_protocol: String,
    ) -> Result<bool, ShellError> {
        let self_url = match CFBundle::main_bundle().bundle_url() {
            Some(url) => url,
            None => return Ok(false),
        };
        let self_path = self_url
            .get_file_system_path(kCFURLPOSIXPathStyle)
            .to_string();

        let default_app = self.get_default_application_for_handler(&extension_or_protocol)?;
        match default_app {
            Some(path) => Ok(path == self_path),
            None => Ok(false),
        }
    }

    pub fn is_default_handler_a_web_browser_for(
        &self,
        extension_or_protocol: String,
    ) -> Result<bool, ShellError> {
        let default_app = match self.get_default_application_for_handler(&extension_or_protocol)? {
            Some(p) => p,
            None => return Ok(false),
        };

        let ns_https_url = match NSURL::URLWithString(&NSString::from_str("https://example.com/")) {
            Some(u) => u,
            None => return Ok(false),
        };

        let browsers_ptr = unsafe {
            LSCopyApplicationURLsForURL(
                &*ns_https_url as *const NSURL as *const c_void,
                K_LS_ROLES_ALL,
            )
        };

        if browsers_ptr.is_null() {
            return Ok(false);
        }

        let browsers = unsafe {
            CFArray::<*const c_void>::wrap_under_create_rule(browsers_ptr as CFArrayRef)
        };
        for i in 0..browsers.len() {
            let browser_url_ref = match browsers.get(i as isize) {
                Some(r) => r,
                None => continue,
            };
            let browser_url_ptr: *const c_void = *browser_url_ref as *const c_void;
            if browser_url_ptr.is_null() {
                continue;
            }
            let browser_path = MacOSShellService::cf_url_to_path(browser_url_ptr)
                .unwrap_or_default();
            if browser_path == default_app {
                return Ok(true);
            }
        }

        Ok(false)
    }

    pub fn enable_launch_on_login(&self) -> Result<bool, ShellError> {
        if self.smapp_service_register() {
            return Ok(true);
        }
        self.enable_launch_on_login_before13()
    }

    pub fn disable_launch_on_login(&self) -> Result<bool, ShellError> {
        if self.smapp_service_unregister() {
            return Ok(true);
        }
        self.disable_launch_on_login_before13()
    }

    pub fn get_launch_on_login_enabled(&self) -> Result<bool, ShellError> {
        if let Some(enabled) = self.smapp_service_status()? {
            return Ok(enabled);
        }
        self.get_launch_on_login_enabled_before13()
    }

    pub fn open_desktop_preferences(&self) -> Result<(), ShellError> {
        let workspace = match Self::shared_workspace() {
            Some(w) => w,
            None => {
                return Err(ShellError::PlatformError(
                    "Could not get shared NSWorkspace".to_string(),
                ))
            }
        };

        let desktop_pane = "/System/Library/PreferencePanes/DesktopScreenEffectsPref.prefPane";
        let ns_url_str = NSString::from_str(desktop_pane);
        let ns_url = NSURL::fileURLWithPath(&ns_url_str);

        unsafe {
            let result: Bool = msg_send![&*workspace, openURL: &*ns_url];
            if result == Bool::NO {
                return Err(ShellError::PlatformError(
                    "NSWorkspace.openURL returned NO for desktop preferences".to_string(),
                ));
            }
        }

        Ok(())
    }

    pub fn open_preferences_pane(&self, pane_id: &str) -> Result<(), ShellError> {
        let workspace = match Self::shared_workspace() {
            Some(w) => w,
            None => {
                return Err(ShellError::PlatformError(
                    "Could not get shared NSWorkspace".to_string(),
                ))
            }
        };

        let url_string = format!(
            "x-apple.systempreferences:com.apple.preference.security?{}",
            pane_id
        );
        let ns_url_str = NSString::from_str(&url_string);
        let ns_url = match NSURL::URLWithString(&ns_url_str) {
            Some(u) => u,
            None => {
                return Err(ShellError::PlatformError(
                    "Failed to create preferences URL".to_string(),
                ))
            }
        };

        unsafe {
            let result: Bool = msg_send![&*workspace, openURL: &*ns_url];
            if result == Bool::NO {
                return Err(ShellError::PlatformError(
                    "NSWorkspace.openURL returned NO for preferences pane".to_string(),
                ));
            }
        }

        Ok(())
    }

    pub fn set_desktop_background(&self, file_path: &str) -> Result<(), ShellError> {
        let workspace = match Self::shared_workspace() {
            Some(w) => w,
            None => {
                return Err(ShellError::PlatformError(
                    "Could not get shared NSWorkspace".to_string(),
                ))
            }
        };

        let ns_url_str = NSString::from_str(file_path);
        let ns_url = NSURL::fileURLWithPath(&ns_url_str);

        unsafe {
            let mut error: *mut Object = std::ptr::null_mut();
            let result: Bool = msg_send![&*workspace, setDesktopImageURL: &*ns_url
                forScreen: std::ptr::null_mut::<Object>()
                options: std::ptr::null_mut::<Object>()
                error: &mut error];
            if !error.is_null() {
                unsafe { CFRelease(error as *mut c_void); }
            }
            if result == Bool::NO {
                return Err(ShellError::PlatformError(
                    "NSWorkspace.setDesktopImageURL returned NO".to_string(),
                ));
            }
        }

        Ok(())
    }

    fn smapp_service_class() -> Option<&'static Class> {
        Class::get(CStr::from_bytes_with_nul(b"SMAppService\0").unwrap())
    }

    fn smapp_service_register(&self) -> bool {
        let cls = match Self::smapp_service_class() {
            Some(c) => c,
            None => return false,
        };
        unsafe {
            let service: *mut Object = msg_send![cls, mainAppService];
            if service.is_null() {
                return false;
            }
            let result: Bool = msg_send![service, registerAndReturnError: std::ptr::null_mut::<c_void>()];
            result == Bool::YES
        }
    }

    fn smapp_service_unregister(&self) -> bool {
        let cls = match Self::smapp_service_class() {
            Some(c) => c,
            None => return false,
        };
        unsafe {
            let service: *mut Object = msg_send![cls, mainAppService];
            if service.is_null() {
                return false;
            }
            let result: Bool = msg_send![service, unregisterAndReturnError: std::ptr::null_mut::<c_void>()];
            result == Bool::YES
        }
    }

    fn smapp_service_status(&self) -> Result<Option<bool>, ShellError> {
        let cls = match Self::smapp_service_class() {
            Some(c) => c,
            None => return Ok(None),
        };
        unsafe {
            let service: *mut Object = msg_send![cls, mainAppService];
            if service.is_null() {
                return Ok(None);
            }
            let status: i64 = msg_send![service, status];
            Ok(Some(status == 1))
        }
    }

    const K_LSSHARESLIST_EMPTY_OPTIONS: u32 = 0;

    fn enable_launch_on_login_before13(&self) -> Result<bool, ShellError> {
        let list_ptr = unsafe {
            LSSharedFileListCreate(
                std::ptr::null_mut::<c_void>(),
                std::ptr::null_mut::<c_void>(),
                std::ptr::null_mut::<c_void>(),
            )
        };
        if list_ptr.is_null() {
            return Ok(false);
        }

        let bundle_url = match CFBundle::main_bundle().bundle_url() {
            Some(u) => u,
            None => return Ok(false),
        };

        let item_ptr = unsafe {
            LSSharedFileListInsertItemURL(
                list_ptr,
                std::ptr::null_mut::<c_void>(),
                std::ptr::null_mut::<c_void>(),
                std::ptr::null_mut::<c_void>(),
                bundle_url.as_concrete_TypeRef() as *const c_void,
                std::ptr::null_mut::<c_void>(),
                std::ptr::null_mut::<c_void>(),
            )
        };

        if item_ptr.is_null() {
            return Ok(false);
        }

        Ok(true)
    }

    fn find_and_maybe_remove_bundle_before13(&self, also_remove: bool) -> Result<bool, ShellError> {
        let list_ptr = unsafe {
            LSSharedFileListCreate(
                std::ptr::null_mut::<c_void>(),
                std::ptr::null_mut::<c_void>(),
                std::ptr::null_mut::<c_void>(),
            )
        };
        if list_ptr.is_null() {
            return Ok(false);
        }

        let snapshot_ptr =
            unsafe { LSSharedFileListCopySnapshot(list_ptr, std::ptr::null_mut::<c_void>()) };
        if snapshot_ptr.is_null() {
            return Ok(false);
        }

        let snapshot: CFArray<*const c_void> =
            unsafe { CFArray::wrap_under_create_rule(snapshot_ptr as CFArrayRef) };
        let bundle_url = match CFBundle::main_bundle().bundle_url() {
            Some(u) => u,
            None => return Ok(false),
        };
        let bundle_path = bundle_url
            .get_file_system_path(kCFURLPOSIXPathStyle)
            .to_string();

        let mut found = false;
        for i in 0..snapshot.len() {
            let item_ref = match snapshot.get(i as isize) {
                Some(r) => r,
                None => continue,
            };
            let item_ptr = *item_ref as *mut c_void;
            if item_ptr.is_null() {
                continue;
            }

            let mut item_url_ptr: *const c_void = std::ptr::null_mut();
            let result = unsafe {
                LSSharedFileListItemCopyResolvedURL(
                    item_ptr,
                    Self::K_LSSHARESLIST_EMPTY_OPTIONS,
                    &mut item_url_ptr,
                )
            };
            if result != NO_ERR || item_url_ptr.is_null() {
                continue;
            }

            let item_path = MacOSShellService::cf_url_to_path(item_url_ptr)
                .unwrap_or_default();
            unsafe { CFRelease(item_url_ptr as *mut c_void); }

            if item_path == bundle_path {
                if also_remove {
                    unsafe { LSSharedFileListItemRemove(list_ptr, item_ptr); }
                }
                found = true;
                break;
            }
        }

        Ok(found)
    }

    fn disable_launch_on_login_before13(&self) -> Result<bool, ShellError> {
        self.find_and_maybe_remove_bundle_before13(true)
    }

    fn get_launch_on_login_enabled_before13(&self) -> Result<bool, ShellError> {
        self.find_and_maybe_remove_bundle_before13(false)
    }

    fn get_default_application_for_handler(
        &self,
        extension_or_protocol: &str,
    ) -> Result<Option<String>, ShellError> {
        if extension_or_protocol.starts_with('.') {
            let ext = &extension_or_protocol[1..];
            let ut_type_class = match Class::get(CStr::from_bytes_with_nul(b"UTType\0").unwrap()) {
                Some(c) => c,
                None => return Ok(None),
            };
            let ns_ext = NSString::from_str(ext);
            unsafe {
                let ut_type: *mut Object =
                    msg_send![ut_type_class, typeWithFilenameExtension: &*ns_ext];
                if ut_type.is_null() {
                    return Ok(None);
                }
                let workspace = match Self::shared_workspace() {
                    Some(w) => w,
                    None => return Ok(None),
                };
                let url: *mut Object = msg_send![
                    &*workspace,
                    URLForApplicationToOpenContentType: &*(ut_type as *mut Object)
                ];
                if url.is_null() {
                    return Ok(None);
                }
                let path_str = MacOSShellService::cf_url_to_path(url as *const c_void);
                unsafe { CFRelease(url as *mut c_void); }
                Ok(path_str)
            }
        } else {
            let scheme_url_str = format!("{}://", extension_or_protocol);
            let ns_scheme_url = match NSURL::URLWithString(&NSString::from_str(&scheme_url_str)) {
                Some(u) => u,
                None => return Ok(None),
            };
            let workspace = match Self::shared_workspace() {
                Some(w) => w,
                None => return Ok(None),
            };
            unsafe {
                let url: *mut Object = msg_send![
                    &*workspace,
                    URLForApplicationToOpenURL: &*ns_scheme_url
                ];
                if url.is_null() {
                    return Ok(None);
                }
                let path_str = MacOSShellService::cf_url_to_path(url as *const c_void);
                unsafe { CFRelease(url as *mut c_void); }
                Ok(path_str)
            }
        }
    }
}

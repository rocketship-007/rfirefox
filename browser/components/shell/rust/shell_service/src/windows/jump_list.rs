// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Windows Jump List implementation.
//! 
//! Uses ICustomDestinationList for creating and managing Jump Lists.

use crate::common::{ShellError, types::JumpListItem, dispatch::dispatch_to_main_thread};
use crate::windows::shell_service::WindowsShellService;

#[cfg(target_os = "windows")]
use windows::Win32::UI::Shell::{
    ICustomDestinationList, IObjectArray, IShellLinkW, ShellLink,
    DEST_LIST_ITEM, KDC_FREQUENT, KDC_RECENT, APPDOCLIST_REMOVE,
};
#[cfg(target_os = "windows")]
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
#[cfg(target_os = "windows")]
use windows::core::{Interface, HSTRING, GUID};
#[cfg(target_os = "windows")]
use windows::Win32::UI::Shell::Common::IPropertyStore;
#[cfg(target_os = "windows")]
use windows::Win32::UI::Shell::PropertiesSystem::{PSGetPropertyKeyFromName, PKEY_Title, PKEY_AppUserModel_ID};
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::MAX_PATH;

impl WindowsShellService {
    /// Updates the Jump List with custom tasks.
    pub(super) fn update_jump_list_impl(&self, items: Vec<JumpListItem>) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.update_jump_list_items(items)
        })
    }

    /// Sets the AppUserModelID for the current process.
    pub(super) fn set_app_user_model_id_impl(&self, id: &str) -> Result<(), ShellError> {
        dispatch_to_main_thread(move || {
            self.set_app_user_model_id_inner(id)
        })
    }

    /// Updates Jump List items using ICustomDestinationList.
    fn update_jump_list_items(&self, items: Vec<JumpListItem>) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            unsafe {
                // Create ICustomDestinationList instance
                let dest_list: ICustomDestinationList = CoCreateInstance(
                    &windows::Win32::UI::Shell::DestinationList,
                    None,
                    CLSCTX_INPROC_SERVER,
                ).map_err(|e| ShellError::ComError(format!("Failed to create DestinationList: {}", e)))?;

                // Begin the list - we'll use the AppUserModelID
                let aumid = HSTRING::from("Mozilla.Firefox");
                let mut max_slots = 0u32;
                dest_list.BeginList(&mut max_slots, &ICustomDestinationList::IID)
                    .map_err(|e| ShellError::ComError(format!("Failed to begin Jump List: {}", e)))?;

                // Add user tasks (custom category)
                let mut object_array = vec![];
                
                for item in items {
                    if item.is_separator {
                        // Separators are handled by not adding an item
                        continue;
                    }

                    // Create a shell link for this task
                    let link: IShellLinkW = CoCreateInstance(
                        &windows::Win32::UI::Shell::ShellLink,
                        None,
                        CLSCTX_INPROC_SERVER,
                    ).map_err(|e| ShellError::ComError(format!("Failed to create ShellLink: {}", e)))?;

                    // Set the path to Firefox executable
                    let exe_path = self.get_application_path_inner()?;
                    let exe_path_wide: Vec<u16> = exe_path.to_string_lossy().encode_utf16().chain(Some(0)).collect();
                    link.SetPath(&HSTRING::from_wide(&exe_path_wide))
                        .map_err(|e| ShellError::ComError(format!("Failed to set link path: {}", e)))?;

                    // Set arguments
                    if let Some(args) = item.arguments {
                        let args_wide: Vec<u16> = args.encode_utf16().chain(Some(0)).collect();
                        link.SetArguments(&HSTRING::from_wide(&args_wide))
                            .map_err(|e| ShellError::ComError(format!("Failed to set link arguments: {}", e)))?;
                    }

                    // Set description
                    let desc_wide: Vec<u16> = item.title.encode_utf16().chain(Some(0)).collect();
                    link.SetDescription(&HSTRING::from_wide(&desc_wide))
                        .map_err(|e| ShellError::ComError(format!("Failed to set link description: {}", e)))?;

                    // Set icon if provided
                    if let Some(icon_path) = item.icon_path {
                        let icon_wide: Vec<u16> = icon_path.to_string_lossy().encode_utf16().chain(Some(0)).collect();
                        link.SetIconLocation(&HSTRING::from_wide(&icon_wide), 0)
                            .map_err(|e| ShellError::ComError(format!("Failed to set link icon: {}", e)))?;
                    }

                    // Set AppUserModelID on the link
                    if let Ok(property_store) = link.cast::<IPropertyStore>() {
                        let aumid_prop = HSTRING::from("Mozilla.Firefox");
                        let mut prop_variant = windows::Win32::System::Com::PROPVARIANT::default();
                        // This is simplified - in practice we'd use InitPropVariantFromString
                        // For now, skip setting AUMID on individual links
                    }

                    object_array.push(link);
                }

                // Convert to IObjectArray and add user tasks
                // This is a simplified implementation - full implementation would create
                // an IObjectArray from the vector of IShellLinkW objects
                
                // For now, we'll use a simplified approach
                // Add the custom category with our tasks
                dest_list.AddUserTasks(&IObjectArray::default())
                    .map_err(|e| ShellError::ComError(format!("Failed to add user tasks: {}", e)))?;

                // Commit the list
                dest_list.CommitList()
                    .map_err(|e| ShellError::ComError(format!("Failed to commit Jump List: {}", e)))?;

                Ok(())
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Sets the AppUserModelID for the current process.
    fn set_app_user_model_id_inner(&self, id: &str) -> Result<(), ShellError> {
        #[cfg(target_os = "windows")]
        {
            use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
            use windows::core::HSTRING;
            
            unsafe {
                let aumid = HSTRING::from(id);
                SetCurrentProcessExplicitAppUserModelID(&aumid)
                    .map_err(|e| ShellError::ComError(format!("Failed to set AppUserModelID: {}", e)))?;
            }
            Ok(())
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ShellError::UnsupportedOperation)
        }
    }

    /// Gets the Firefox executable path.
    fn get_application_path_inner(&self) -> Result<std::path::PathBuf, ShellError> {
        // This would typically use the C++ GetApplicationFile or mozilla::GetInstallDirectory
        // For now, return a placeholder
        Err(ShellError::PlatformError("Not yet implemented".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::types::{JumpListItem, JumpListAction};

    #[test]
    fn test_jump_list_item_creation() {
        let item = JumpListItem {
            title: "New Window".to_string(),
            action: JumpListAction::NewWindow,
            arguments: Some("-new-window".to_string()),
            icon_path: None,
            is_separator: false,
        };
        
        assert_eq!(item.title, "New Window");
        assert_eq!(item.action, JumpListAction::NewWindow);
        assert!(!item.is_separator);
    }
}
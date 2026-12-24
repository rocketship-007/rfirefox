# Data Model: Migrate Shell Service to Rust

## Entities

### ShellService
**Description**: Core XPCOM component implementing `nsIShellService`. Platform-agnostic facade that delegates to platform-specific implementations.

**Fields**:
- `platform_impl: Box<dyn PlatformShellService>` - Platform-specific implementation (Windows, macOS, Linux)
- `initialized: AtomicBool` - Tracks initialization state

**Relationships**:
- Owns one `PlatformShellService` implementation
- Registered as CID `{...}` / ContractID `@mozilla.org/shell/service;1`

**Validation Rules**:
- Must be initialized before any method calls
- Thread-affine: main thread only

**State Transitions**:
```
Uninitialized → Initializing → Ready
                    ↓
              Failed (fallback to C++)
```

---

### PlatformShellService (Trait)
**Description**: Platform abstraction trait defining the shell service interface. Implemented by `WindowsShellService`, `MacOSShellService`, `GNOMEShellService`.

**Methods**:
- `is_default_browser() -> Result<bool, ShellError>`
- `set_default_browser(claim_all: bool) -> Result<(), ShellError>`
- `register_protocol_handlers() -> Result<(), ShellError>`
- `unregister_protocol_handlers() -> Result<(), ShellError>` (for custom protocols; OS handles http/https unregistration)
- `update_jump_list(items: Vec<JumpListItem>) -> Result<(), ShellError>` (Windows only)
- `update_dock_menu(items: Vec<DockMenuItem>) -> Result<(), ShellError>` (macOS only)
- `update_desktop_actions(items: Vec<DesktopAction>) -> Result<(), ShellError>` (Linux only)

**Validation Rules**:
- All methods must be called on main thread
- Errors must be convertible to `nsresult`

---

### WindowsShellService
**Description**: Windows implementation using WinRT/COM APIs via `windows` crate.

**Fields**:
- `app_user_model_id: String` - "Mozilla.Firefox"
- `jump_list: Option<ICustomDestinationList>` - COM object for Jump List
- `protocol_registrar: ProtocolHandler` - Handles protocol registration (see protocol_handler.rs)

**Platform-Specific Fields**:
- `user_choice_dialog: Option<IApplicationAssociationRegistrationUI>` - For default browser prompt

**Validation Rules**:
- COM must be initialized (CoInitializeEx) on main thread
- `AppUserModelID` must be set before Jump List operations
- User Choice dialog requires user interaction (async)

---

### MacOSShellService
**Description**: macOS implementation using Objective-C runtime via `objc2` crate.

**Fields**:
- `dock_tile: Retained<NSDockTile>` - Dock tile for menu/badge
- `shared_file_list: Retained<LSSharedFileList>` - For default browser
- `workspace: Retained<NSWorkspace>` - For URL handling (openURL, protocol launch)

**Validation Rules**:
- All ObjC calls on main thread (AppKit requirement)
- `NSDockTile` menu updates must not block
- `LSSharedFileList` modifications require user consent
- `NSWorkspace` used for opening URLs and launching protocols

---

### GNOMEShellService
**Description**: Linux/GNOME implementation. Phase 1 uses FFI to C++ `nsGNOMEShellDBusHelper`; Phase 2 uses `zbus` directly.

**Fields (Phase 1 - FFI)**:
- `dbus_helper: *mut nsGNOMEShellDBusHelper` - Opaque pointer to C++ helper
- `desktop_file_path: PathBuf` - Path to firefox.desktop

**Fields (Phase 2 - zbus)**:
- `connection: zbus::blocking::Connection` - DBus system/session connection
- `proxy: zbus::blocking::Proxy` - GNOME Shell proxy

**Validation Rules**:
- DBus operations on main thread (or dedicated thread with sync)
- Desktop file modifications atomic (write temp, rename)
- FFI calls must uphold Rust safety invariants

---

### JumpListItem
**Description**: Represents a single item in Windows Jump List.

**Fields**:
- `title: String` - Display name (e.g., "New Window")
- `action: JumpListAction` - Enum: NewWindow, NewPrivateWindow, Preferences, etc.
- `arguments: Option<String>` - Command-line arguments
- `icon_path: Option<PathBuf>` - Optional icon
- `is_separator: bool` - Visual separator

**Validation Rules**:
- `title` must not be empty
- `action` must be valid enum variant
- Maximum items per Jump List: ~20 (OS limit)

---

### DockMenuItem
**Description**: Represents a single item in macOS Dock menu.

**Fields**:
- `title: String` - Display name
- `action: DockMenuAction` - Enum: NewWindow, NewPrivateWindow, Preferences, Quit, etc.
- `key_equivalent: Option<String>` - Keyboard shortcut
- `enabled: bool` - Enabled state
- `is_separator: bool` - Visual separator

**Validation Rules**:
- `title` must not be empty
- `key_equivalent` must be valid macOS key equivalent format
- Menu must not exceed reasonable size (~15 items)

---

### DesktopAction
**Description**: Represents a desktop entry action (Linux/GNOME).

**Fields**:
- `id: String` - Action ID (e.g., "new-window")
- `name: String` - Display name
- `exec: String` - Exec line with placeholders (e.g., "firefox --new-window %u")
- `icon: Option<String>` - Icon name

**Validation Rules**:
- `id` must be lowercase alphanumeric with hyphens
- `exec` must contain Firefox binary name
- Written to `.desktop` file at install time (static)

---

### ProtocolRegistration
**Description**: Represents a protocol handler registration.

**Fields**:
- `protocol: String` - Scheme (e.g., "http", "https", "firefoxurl")
- `command: String` - Launch command with `%1` placeholder
- `description: String` - Human-readable description
- `icon: Option<PathBuf>` - Icon for protocol
- `scope: RegistrationScope` - Enum: User, Machine (Windows only)

**Validation Rules**:
- `protocol` must be valid URI scheme (RFC 3986)
- `command` must contain `%1` or `%u` placeholder
- Windows: registry writes require appropriate permissions
- macOS: requires `CFBundleURLTypes` in Info.plist
- Linux: requires `.desktop` MimeType/X-Scheme-Handler entries

---

### ShellError
**Description**: Unified error type for shell service operations.

**Variants**:
- `PlatformError(String)` - Platform-specific error message
- `PermissionDenied` - OS denied operation (e.g., managed policy)
- `NotInitialized` - Service not initialized
- `InvalidArgument(String)` - Invalid input parameter
- `UnsupportedOperation` - Operation not supported on platform
- `FfiError(String)` - FFI boundary error

**Conversion**:
- Implements `From<ShellError> for nsresult`
- Maps to appropriate `NS_ERROR_*` codes

---

## Constraints Summary

| Entity | Field | Constraint |
|--------|-------|------------|
| ShellService | platform_impl | Must be set before first use |
| WindowsShellService | app_user_model_id | Must equal "Mozilla.Firefox" |
| WindowsShellService | jump_list | COM object, requires CoInitializeEx |
| MacOSShellService | dock_tile | Main thread only (AppKit) |
| GNOMEShellService | dbus_helper | FFI pointer, must not be null |
| JumpListItem | title | Non-empty, ≤ 260 chars |
| DockMenuItem | title | Non-empty |
| DesktopAction | id | Lowercase alphanumeric + hyphen |
| ProtocolRegistration | protocol | Valid URI scheme |
| ProtocolRegistration | command | Must contain placeholder |

---

## State Machine: Default Browser Registration

```
User Requests Default
         │
         ▼
┌─────────────────────┐
│ Check Current       │
│ Default Status      │
└─────────┬───────────┘
          │
    ┌─────┴─────┐
    ▼           ▼
 Already     Not Default
 Default      │
    │         ▼
    │  ┌─────────────┐
    │  │ Platform    │
    │  │ Registration│
    │  └──────┬──────┘
    │         │
    │    ┌────┴────┐
    │    ▼         ▼
    │ Success   Failure
    │    │         │
    │    ▼         ▼
    │ Update   Show Error/
    │ Telemetry  Fallback
    │    │         │
    └────┴─────────┘
         │
         ▼
   Complete
```
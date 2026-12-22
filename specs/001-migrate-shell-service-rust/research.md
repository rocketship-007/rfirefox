# Research: Migrate Shell Service to Rust

## 1. External Crate Evaluation (Principle IX)

### `windows` crate (Windows WinRT/COM)
**Decision**: Use `windows` crate (version 0.58+)
**Rationale**: 
- Provides safe, generated bindings for WinRT and COM APIs
- Required for: `IJumpList`, `ICustomDestinationList`, `IApplicationAssociationRegistration`, `IApplicationActivationManager`, User Choice dialog (`IApplicationAssociationRegistrationUI`)
- Alternative `winapi`/`winreg` requires manual unsafe bindings, higher maintenance burden
- Already used in `browser/components/shell/rust/shell_windows/` (existing precedent)
- MSRV compatible with Firefox toolchain

**Alternatives considered**: 
- `winapi` + manual COM - Rejected: excessive unsafe code, no WinRT support
- `com-rs` - Rejected: unmaintained, limited WinRT support

### `objc2` crate (macOS Objective-C interop)
**Decision**: Use `objc2` crate (version 0.6+)
**Rationale**:
- Modern, actively maintained Objective-C runtime bindings
- Required for: `NSDockTile`, `LSSharedFileList`, `LSRegisterURL`, `NSWorkspace`
- Alternative `cocoa` crate is deprecated and unmaintained
- Alternative `block2` + raw `objc` - Rejected: too low-level, manual memory management
- Provides ARC-compatible memory management

**Alternatives considered**:
- `cocoa` crate - Rejected: deprecated, no updates since 2020
- Core Foundation C API via `core-foundation-rs` - Rejected: incomplete for Dock/LaunchServices

### `zbus` crate (Linux DBus)
**Decision**: Use `zbus` crate (version 4+) for new implementation; FFI to existing C++ helper as transitional bridge
**Rationale**:
- Pure Rust DBus implementation, async support via `tokio` (but can use blocking API)
- Required for: GNOME desktop actions (`org.gnome.Shell`), `xdg-desktop-portal`, protocol registration
- Alternative `dbus` crate - Rejected: older, less maintained, no async
- FFI to `nsGNOMEShellDBusHelper` - Accepted as transitional: avoids rewriting complex DBus logic in first migration; can migrate to pure `zbus` in follow-up

**Alternatives considered**:
- `dbus` crate - Rejected: legacy, limited maintenance
- `dbus-rs` - Rejected: same as above
- Pure FFI to C++ helper - Accepted as Phase 1 approach; pure Rust in Phase 2

### Dependency Justification Summary
| Crate | Purpose | Lines of unsafe avoided | Maintenance burden |
|-------|---------|------------------------|-------------------|
| `windows` | WinRT/COM, Jump List, Default Browser, Protocols | ~2000 | Low (generated) |
| `objc2` | Dock menu, Default Browser, Protocols | ~1500 | Low (well-maintained) |
| `zbus` | Desktop actions, Protocols (Phase 2) | ~1000 | Medium (async runtime) |

All three are well-established in the Rust ecosystem with active maintenance.

---

## 2. XPCOM Rust Component Registration Patterns

### Component Registration
Firefox uses `gkrust` build system integration. Rust XPCOM components are registered via:
1. `Cargo.toml` with `crate-type = ["cdylib", "rlib"]`
2. `build.rs` that emits `rustc-cdylib-link-arg` for XPCOM glue
3. GN template `rust_xpcom_component` in `toolkit/library/rust/` (or similar)
4. Component manifest (`.manifest` file) listing CIDs and contracts

### Existing Pattern: `shell_windows`
The `browser/components/shell/rust/shell_windows/` component demonstrates:
- `Cargo.toml` with `xpcom` crate dependency
- `build.rs` linking against `xpcomglue`
- Rust struct implementing XPCOM interfaces via `#[xpcom]` macro
- Registration in `moz.build` via `RustXPCOMLibrary`

### Key Files to Reference
- `xpcom/rust/xpcom/src/components.rs` - Component registration macros
- `xpcom/rust/xpcom/src/lib.rs` - XPCOM runtime initialization
- `toolkit/library/rust/moz.build` - GN templates for Rust XPCOM
- `browser/components/shell/rust/shell_windows/moz.build` - Example integration

### Registration Steps for New Component
1. Create `Cargo.toml` in `browser/components/shell/rust/shell_service/`
2. Create `build.rs` for linking
3. Implement components with `#[xpcom]` macro
4. Add `RustXPCOMLibrary` to `browser/components/shell/moz.build`
5. Create component manifest (or use existing C++ manifest with Rust CIDs)

---

## 3. Platform-Specific Default Browser APIs

### Windows 10/11
**APIs**:
- `IApplicationAssociationRegistration::QueryCurrentDefault` - Check default
- `IApplicationAssociationRegistration::SetAppAsDefault` - Set default (deprecated on 10/11)
- **Windows 10 1809+**: `IApplicationAssociationRegistrationUI::ShowUserChoice` - User Choice dialog (required)
- **Windows 11**: `IApplicationAssociationRegistration::SetAppAsDefaultAll` - Set all defaults
- Registry fallback: `HKEY_CURRENT_USER\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\http\UserChoice`

**Implementation notes**:
- Must handle per-user vs machine-wide registration
- Enterprise policies via `HKLM\Software\Policies\Microsoft\Windows\System` can block changes
- ARM64 requires same APIs (WoW64 for 32-bit, native for 64-bit)

### macOS 11+
**APIs**:
- `LSCopyDefaultRoleHandlerForContentType` / `LSSetDefaultRoleHandlerForContentType` - Default browser (deprecated but functional)
- **Modern**: `LSSharedFileList` + `LSSharedFileListInsertItemURL` - Login items / default handlers
- `NSWorkspace.shared.open` - Launch browser
- `LSRegisterURL` - Register bundle as URL handler

**Implementation notes**:
- Requires `.app` bundle with proper `CFBundleURLTypes` in Info.plist
- Sandboxed apps need entitlements
- User consent via system dialog (cannot be bypassed)

### Linux/GNOME
**APIs**:
- `xdg-settings get default-web-browser` / `xdg-settings set default-web-browser firefox.desktop`
- `gio mime x-scheme-handler/http` - Query/set MIME handlers
- `.desktop` file `MimeType=` and `X-Scheme-Handler` entries
- GNOME: `org.gnome.desktop.default-applications.browser` GSettings key

**Implementation notes**:
- Desktop-environment agnostic via `xdg-utils` (preferred)
- GNOME-specific via GSettings for tighter integration
- KDE/Plasma uses different mechanisms (out of scope per EX-001)
- Flatpak/snap have portal restrictions (`xdg-desktop-portal`)

---

## 4. Shell Integration APIs

### Windows Jump Lists
**API**: `ICustomDestinationList` + `IJumpList` (via `windows::Win32::UI::Shell`)
**Tasks**: 
- `BeginList` / `AppendCategory` / `AppendKnownCategory` / `CommitList`
- Categories: `KDC_FREQUENT`, `KDC_RECENT`, custom tasks
- Custom tasks: `IShellLink` with `PKEY_AppUserModel_ID`

**Implementation notes**:
- Requires `AppUserModelID` (set via `SetCurrentProcessExplicitAppUserModelID`)
- Firefox uses `Mozilla.Firefox` as AUMID
- Jump List updates should be debounced (200ms target)

### macOS Dock Menu
**API**: `NSDockTile` + `NSMenu` (via `objc2::rc::Retained<NSDockTile>`)
**Tasks**:
- `NSApp.dockTile.setMenu(menu)` - Set custom menu
- Menu items: `NSMenuItem` with actions targeting `NSApp`
- Standard items: New Window, New Private Window, Preferences

**Implementation notes**:
- Menu updates on main thread only
- Dynamic items (recent windows) require `NSDockTile` badge/label updates
- Private window item only in non-private browsing mode

### Linux/GNOME Desktop Actions
**API**: `.desktop` file `Actions=` entries + `Exec=` with `%u` placeholder
**Example**:
```ini
[Desktop Action new-window]
Name=New Window
Exec=firefox --new-window

[Desktop Action new-private-window]
Name=New Private Window
Exec=firefox --private-window
```

**Implementation notes**:
- Static at install time (generated by build system)
- Dynamic updates not supported (unlike Windows/macOS)
- Requires `.desktop` file regeneration on Firefox update

---

## 5. Protocol Handler Registration

### Windows
**Registry locations**:
- `HKCU\Software\Classes\<protocol>\shell\open\command` - User-level
- `HKLM\Software\Classes\<protocol>\shell\open\command` - Machine-level (admin)
- `firefoxurl` custom protocol: `HKCU\Software\Classes\firefoxurl`

**Implementation**:
- Write `firefox.exe -osint -url "%1"` as command
- Register `URL Protocol` string value
- `IApplicationAssociationRegistration` for HTTP/HTTPS

### macOS
**Info.plist** `CFBundleURLTypes`:
```xml
<key>CFBundleURLTypes</key>
<array>
  <dict>
    <key>CFBundleURLSchemes</key>
    <array><string>http</string><string>https</string><string>firefoxurl</string></array>
    <key>CFBundleURLName</key><string>Web site URL</string>
  </dict>
</array>
```
**Runtime**: `LSRegisterURL` for dynamic registration

### Linux
**`.desktop` file** `MimeType` and `X-Scheme-Handler`:
```ini
MimeType=text/html;text/xml;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;x-scheme-handler/firefoxurl;
X-Scheme-Handler=http;https;firefoxurl;
```
**Runtime**: `xdg-mime default firefox.desktop x-scheme-handler/http`

---

## 6. Mozilla Build System Integration

### GN Templates
Key templates in `toolkit/library/rust/`:
- `rust_library` - Basic Rust library
- `rust_xpcom_library` - XPCOM component (links xpcomglue)
- `rust_static_library` - Static library for embedding

### moz.build Configuration
```python
RustXPCOMLibrary('shell_service')
```

### Cargo Configuration
Firefox uses a shared `Cargo.toml` workspace at root. Component `Cargo.toml` specifies:
```toml
[package]
name = "shell_service"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
xpcom = { path = "../../../xpcom/rust/xpcom" }
moz_task = { path = "../../../xpcom/rust/moz_task" }
nsstring = { path = "../../../xpcom/rust/nsstring" }
nserror = { path = "../../../xpcom/rust/nserror" }
windows = { version = "0.58", features = ["Win32_UI_Shell", "Win32_System_Com", "Win32_Foundation"], cfg(target_os = "windows") }
objc2 = { version = "0.6", features = ["foundation", "app_kit"], cfg(target_os = "macos") }
zbus = { version = "4", features = ["blocking", "xml"], cfg(target_os = "linux") }
```

### Build Flags for Rollback
Add `MOZ_RUST_SHELL_SERVICE` build flag (default: enabled for testing, can force C++):
```python
# In moz.build
if CONFIG['MOZ_RUST_SHELL_SERVICE']:
    RustXPCOMLibrary('shell_service')
else:
    # Use C++ implementation
    pass
```

---

## 7. Thread Safety and Main-Thread Dispatch

### Requirements
- XPCOM components are typically main-thread only (apartment-threaded)
- Shell operations (registry, COM, ObjC, DBus) often require main thread
- `moz_task` provides `TaskQueue::main()` for dispatching

### Pattern
```rust
use moz_task::TaskQueue;

fn on_main_thread<F: FnOnce() + Send + 'static>(f: F) {
    TaskQueue::main().dispatch(f).unwrap();
}

// In XPCOM method:
fn is_default_browser(&self) -> Result<bool, nsresult> {
    let (tx, rx) = std::sync::mpsc::channel();
    TaskQueue::main().dispatch(move || {
        let result = self.check_default_browser_platform();
        tx.send(result).unwrap();
    }).unwrap();
    rx.recv().unwrap()
}
```

### Existing Shell Service Thread Model
- C++ implementation: Main-thread only (NS_IMPL_ISUPPORTS)
- Callers: UI thread (preferences, startup, external protocol handlers)
- Rust must preserve same thread affinity

---

## 8. Testing Strategy

### Existing C++ gtests
Location: `browser/components/shell/test/gtest/`
- `ShellLinkTests.cpp`
- `WindowsDefaultBrowserTests.cpp`
- `LimitedAccessFeatureTests.cpp`
- `WindowsUIElementTests.cpp`

**Strategy**: Keep C++ gtests unchanged; they test via XPCOM interfaces. Rust implementation will be exercised when registered.

### New Rust Unit Tests
Location: `browser/components/shell/rust/shell_service/src/` (inline `#[cfg(test)]`)
- Test platform abstraction traits
- Test error handling
- Test URL sanitization
- Mock platform APIs where possible

### Integration Tests
- `mach gtest ShellService` - Runs C++ gtests against Rust implementation
- `mach mochitest browser/components/shell/test/` - Browser chrome tests
- Manual verification on each platform

### Test Execution
```bash
# Build with Rust shell service
./mach build browser/components/shell/rust/shell_service

# Run gtests
./mach gtest ShellService

# Run specific test
./mach gtest WindowsDefaultBrowserTests
```

---

## 9. Rollback Mechanism Design

### Build Flag
`MOZ_RUST_SHELL_SERVICE` (in `moz.configure` or `moz.build`):
- Default: `true` (enabled)
- Can be set to `false` via `--disable-rust-shell-service` configure flag
- When `false`: C++ implementation compiled and registered

### Runtime Detection
```rust
// In component registration
#[cfg(feature = "rust_impl")]
fn register_rust_components() { ... }

#[cfg(not(feature = "rust_impl"))]
fn register_cpp_components() { ... }
```

### Telemetry
Add scalar `browser.shell_service.implementation` with values:
- `rust` - Rust implementation active
- `cpp` - C++ implementation active (fallback)

Record at component registration time.

---

## 10. Telemetry Integration

### Scalars to Add
In `browser/components/shell/metrics.yaml` (or `browser/components/shell/moz.build`):
```yaml
browser.shell_service.implementation:
  kind: string
  bug_numbers: [1234567]
  description: Which shell service implementation is active (rust/cpp)
  release_channel_collection: opt-in
  expires: never
```

### Recording
```rust
use glean::metrics::StringMetric;

static SHELL_SERVICE_IMPL: StringMetric = StringMetric::new("browser.shell_service.implementation");

fn record_implementation() {
    #[cfg(feature = "rust_impl")]
    SHELL_SERVICE_IMPL.set("rust");
    #[cfg(not(feature = "rust_impl"))]
    SHELL_SERVICE_IMPL.set("cpp");
}
```

---

## Summary of Decisions

| Topic | Decision | Status |
|-------|----------|--------|
| Windows API crate | `windows` (WinRT/COM) | ✅ Confirmed |
| macOS API crate | `objc2` | ✅ Confirmed |
| Linux DBus crate | `zbus` (Phase 2), FFI to C++ helper (Phase 1) | ✅ Confirmed |
| XPCOM registration | `RustXPCOMLibrary` GN template | ✅ Confirmed |
| Thread model | Main-thread only via `moz_task` | ✅ Confirmed |
| Rollback | Build flag `MOZ_RUST_SHELL_SERVICE` | ✅ Confirmed |
| Telemetry | Scalar `browser.shell_service.implementation` | ✅ Confirmed |
| Testing | C++ gtests + Rust unit tests | ✅ Confirmed |
| Platform scope | Windows, macOS, Linux/GNOME only | ✅ Per spec EX-001 |

---

## Open Questions for Implementation (Resolved)

1. **macOS implementation**: No existing C++ `nsMacShellService.cpp` - need to implement from scratch using `objc2`. **Resolved**: `nsMacShellService.mm` exists and implements `nsIMacShellService`; Rust implementation will be greenfield.
2. **Linux DBus**: Start with FFI to `nsGNOMEShellDBusHelper`, migrate to `zbus` in follow-up. **Resolved**: Phase 1 uses FFI bridge (restricted to specific methods per EX-004); Phase 2 task T092 replaces with pure `zbus`.
3. **ARM64 Windows**: Verify `windows` crate works on ARM64 (should, uses WinRT). **Resolved**: `windows` crate supports ARM64 via WinRT; test on ARM64 hardware.
4. **Flatpak/Snap**: Protocol handler registration may need portal integration. **Resolved**: Use `xdg-desktop-portal` APIs where needed; out of scope for Phase 1 per EX-001.
5. **Enterprise policies**: Ensure Rust implementation respects existing policy checks. **Resolved**: Added tasks T039c, T094, T095a for policy verification.

---

## FFI Bridge Sunset Plan (EX-004)

**Phase 1 (Current)**: FFI to C++ `nsGNOMEShellDBusHelper`
- Restricted methods: `getDesktopEntryStatus`, `requestInstallDynamicLauncher`, `requestUninstallDynamicLauncher`, `getGSettingsString`, `setGSettingsString`, `getArgv0`, `getGlibPrgname`
- FFI declarations in `src/ffi/gnome_dbus.rs`
- C++ helper built as static library

**Phase 2 (Required for full migration)**: Pure Rust `zbus` implementation
- Replace FFI bridge with `zbus::blocking::Connection` + GNOME Shell proxy
- Remove `src/ffi/gnome_dbus.rs` and C++ helper dependency
- Update `Cargo.toml` to enable `zbus` feature
- Component NOT considered fully Rust-migrated until Phase 2 complete

**Acceptance Criterion for Phase 2**: All Linux/GNOME functionality works without C++ helper; FFI bridge code removed.
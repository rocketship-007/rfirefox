# Implementation Plan: Migrate Shell Service to Rust

**Branch**: `001-migrate-shell-service-rust` | **Date**: 2026-12-22 | **Spec**: [spec.md](./spec.md)

## Summary

Migrate the Firefox Shell Service components (`nsIShellService`, `nsIWindowsShellService`, `nsIGNOMEShellService`) from C++ to Rust. This is the first RFIREFOX migration, establishing the pattern for future C++ to Rust component migrations. The shell service handles default browser detection/registration, shell integration (Jump Lists, Dock menus, desktop actions), and protocol handler registration/launch across Windows, macOS, and Linux/GNOME.

Technical approach: Implement XPCOM components in Rust using the existing `xpcom` crate, integrate via Mozilla's build system (gn + cargo), preserve all existing XPCOM interfaces and CIDs, use platform-native Rust crates (`windows` for WinRT/COM, `objc2` for macOS, `zbus`/`dbus` for Linux), and maintain the C++ implementation as a fallback during transition.

## Technical Context

**Language/Version**: Rust 1.78+ (MSRV aligned with Firefox's toolchain), C++17 for FFI glue

**Primary Dependencies**:
- `xpcom` crate (in-tree: `xpcom/rust/xpcom`) - XPCOM component infrastructure
- `moz_task` crate (in-tree: `xpcom/rust/moz_task`) - Main thread task dispatch
- `nsstring` crate (in-tree: `xpcom/rust/nsstring`) - XPCOM string handling
- `nserror` crate (in-tree: `xpcom/rust/nserror`) - XPCOM error handling
- `windows` crate (external) - WinRT/COM APIs for Windows shell integration
- `objc2` crate (external) - Objective-C runtime interop for macOS
- `zbus` or `dbus` crate (external) - DBus for Linux/GNOME (or FFI to existing C++ helper)
- `gkrust_utils` crate (in-tree) - Gecko Rust utilities

**Storage**: N/A (stateless service, uses OS registry/preferences)

**Testing**: 
- Existing gtests (C++) continue to work via XPCOM interfaces
- New Rust unit tests via `cargo test`
- Integration tests via `mach gtest` and `mach mochitest`

**Target Platform**: Windows 10/11 (x64, ARM64), macOS 11+ (x64, ARM64), Linux (GNOME 40+, x64, ARM64)

**Project Type**: XPCOM component library (shared library loaded by Firefox)

**Performance Goals**: (See spec.md PR-001 through PR-006 for authoritative requirements with measurement methodology)
- Default browser check: ≤ 50ms (cached), ≤ 500ms (uncached)
- Default browser registration: ≤ 500ms
- Shell integration updates: ≤ 200ms
- Protocol handler launch overhead: ≤ 50ms
- Cold start initialization: ≤ 10ms
- Memory usage increase: ≤ 10% RSS delta
- CI regression threshold: >5% fails

**Constraints**: 
- Must preserve binary compatibility of all XPCOM interfaces
- Must not increase memory usage > 10%
- Must integrate with Mozilla's gn/cargo build system
- Must work within Firefox's single-process and multi-process (e10s) architectures
- Must respect main-thread affinity requirements
- Unsafe Rust must be minimized and documented

**Scale/Scope**: 
- ~4 XPCOM interfaces (nsIShellService, nsIWindowsShellService, nsIGNOMEShellService, nsIMacShellService), ~5 C++ implementation classes
- ~2000 lines of C++ to migrate
- 3 platform-specific backends (Windows, macOS, Linux/GNOME)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Rust is the Target Implementation Language | ✅ PASS | Core migration objective |
| II. Preserve Existing Firefox Functionality | ✅ PASS | Spec requires 100% functional equivalence |
| III. Replace Actual Implementations Rather Than Creating Wrappers | ⚠️ CONCERN | Linux DBus uses transitional FFI bridge to C++ helper (EX-004); Phase 2 must replace with pure `zbus` |
| IV. Never Unnecessarily Rewrite Existing Rust Implementations | ✅ PASS | No existing Rust shell service; using existing `xpcom`, `moz_task`, `nsstring` crates |
| V. Never Remove Working Code Before Replacement Verified | ✅ PASS | C++ implementation retained behind build flag until verified |
| VI. Preserve Existing APIs and Compatibility Contracts | ✅ PASS | All XPCOM interfaces, CIDs, category registrations preserved |
| VII. No Placeholders, Fake Implementations, or Simulated Functionality | ⚠️ CONCERN | FFI bridge is transitional placeholder (EX-004); sunset task required |
| VIII. No Indiscriminate Mass Translation | ✅ PASS | Component-by-component with acceptance criteria |
| IX. No Unnecessary Dependencies | ✅ PASS | External crates justified in research.md with alternatives evaluated |
| X. No Unnecessary Architecture Changes | ✅ PASS | Trait-based abstraction mirrors existing platform-specific structure |
| XI. All Migrations Must Have Measurable Acceptance Criteria | ✅ PASS | Spec defines 11 measurable ACs |

**Gates requiring attention**: 
- Principle III/VII: Linux DBus FFI bridge (EX-004) is a transitional wrapper/placeholder. Phase 2 task T092 (replace FFI with pure `zbus`) must be completed before component is considered fully Rust-migrated.
- Principle IX: Resolved - see research.md for `windows`, `objc2`, `zbus` justification.

## Project Structure

### Documentation (this feature)

```text
specs/001-migrate-shell-service-rust/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
└── tasks.md             # Phase 2 output (not created by /speckit.plan)
```

### Source Code (repository root)

```text
browser/components/shell/
├── rust/
│   ├── shell_service/
│   │   ├── Cargo.toml
│   │   ├── build.rs
│   │   ├── src/
│   │   │   ├── lib.rs              # XPCOM module registration
│   │   │   ├── shell_service.rs    # nsIShellService implementation
│   │   │   ├── windows/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── shell_service.rs    # nsIWindowsShellService
│   │   │   │   ├── default_browser.rs  # Default browser logic
│   │   │   │   ├── jump_list.rs        # Jump List implementation
│   │   │   │   └── protocol_handler.rs # Protocol registration
│   │   │   ├── macos/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── shell_service.rs    # macOS shell service
│   │   │   │   ├── default_browser.rs  # Default browser logic
│   │   │   │   ├── dock_menu.rs        # Dock menu implementation
│   │   │   │   └── protocol_handler.rs # Protocol registration
│   │   │   └── linux/
│   │   │       ├── mod.rs
│   │   │       ├── shell_service.rs    # nsIGNOMEShellService
│   │   │       ├── default_browser.rs  # Default browser logic
│   │   │       ├── desktop_actions.rs  # Desktop entry actions
│   │   │       └── protocol_handler.rs # Protocol registration
│   │   │   ├── common/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── traits.rs           # Platform abstraction traits
│   │   │   │   ├── error.rs            # Error types
│   │   │   │   └── util.rs             # Shared utilities
│   │   │   └── ffi/
│   │   │       ├── mod.rs
│   │   │       └── gnome_dbus.rs       # FFI to existing C++ DBus helper
│   │   └── shell_windows/              # Existing Rust code (reuse)
│   │       └── src/
│   │           ├── lib.rs
│   │           ├── taskbar/
│   │           │   ├── mod.rs
│   │   │   ├── ffi.rs
│   │           │   ├── winrt.rs
│   │           │   ├── com.rs
│   │           │   └── shortcut.rs
│   │           ├── limited_access_features.rs
│   │           └── secondary_tiles.rs
├── nsShellService.cpp              # Original C++ (retained)
├── nsShellService.h
├── nsWindowsShellService.cpp
├── nsWindowsShellService.h
├── nsGNOMEShellService.cpp
├── nsGNOMEShellService.h
├── nsGNOMEShellDBusHelper.cpp
├── nsGNOMEShellDBusHelper.h
├── nsMacShellService.h             # macOS (stub, to be implemented)
├── WindowsDefaultBrowser.cpp
├── WindowsDefaultBrowser.h
├── WindowsUserChoice.cpp
├── WindowsUserChoice.h
├── WindowsUIElement.cpp
├── WindowsUIElement.h
├── WindowsUIOverlayImage.cpp
├── WindowsUIOverlayImage.h
├── nsShellService.h
├── moz.build
└── test/
    └── gtest/
        ├── ShellLinkTests.cpp
        ├── WindowsDefaultBrowserTests.cpp
        ├── LimitedAccessFeatureTests.cpp
        └── WindowsUIElementTests.cpp
```

**Structure Decision**: The shell service follows Firefox's existing pattern of platform-specific subdirectories under a common component. The new Rust code lives in `browser/components/shell/rust/shell_service/` mirroring the existing `browser/components/shell/rust/shell_windows/` structure. Platform-specific implementations are isolated in `windows/`, `macos/`, `linux/` submodules with a common trait-based abstraction layer.

**C++ to Rust Migration Mapping**:
| C++ File | Rust Replacement | Notes |
|----------|------------------|-------|
| `nsWindowsShellService.cpp` | `src/windows/shell_service.rs` | Implements nsIWindowsShellService |
| `nsGNOMEShellService.cpp` | `src/linux/shell_service.rs` | Implements nsIGNOMEShellService |
| `nsMacShellService.mm` | `src/macos/shell_service.rs` | Implements nsIMacShellService |
| `nsShellService.cpp` | `src/lib.rs` (nsIShellService impl) | Base class functionality |
| `WindowsDefaultBrowser.cpp` | `src/windows/default_browser.rs` | Windows default browser logic |
| `nsGNOMEShellDBusHelper.cpp` | `src/ffi/gnome_dbus.rs` (FFI) + Phase 2 `zbus` | Transitional FFI bridge |

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| External crate: `windows` (WinRT/COM) | Required for Windows Jump Lists, protocol registration, User Choice dialog | Win32 API via `winapi` is lower-level, more unsafe, harder to maintain; `windows` crate provides safe abstractions |
| External crate: `objc2` (Objective-C) | Required for macOS Dock menu, default browser via LSSharedFileList | No pure-Rust alternative; `cocoa` crate is deprecated; `objc2` is modern, maintained |
| External crate: `zbus` (DBus) | Required for GNOME desktop actions, protocol registration (Phase 2) | Existing C++ DBus helper can be called via FFI (fallback), but `zbus` enables pure-Rust implementation |
| FFI to C++ `nsGNOMEShellDBusHelper` | Transitional: avoids rewriting complex DBus logic in first migration | Full `zbus` implementation deferred to Phase 2; FFI is temporary bridge. **Constitution concern**: Principles III/VII - this is a wrapper/placeholder. Must be replaced in Phase 2. |
| Principle III/VII: Linux DBus FFI bridge | Transitional wrapper around C++ helper | Pure Rust `zbus` implementation required in Phase 2 before component considered fully Rust-migrated |

---

## Phase 0: Research

### Research Tasks

1. **External crate evaluation** - Justify `windows`, `objc2`, `zbus` dependencies per Principle IX
2. **XPCOM Rust component registration patterns** - How to register Rust XPCOM components in gn/cargo
3. **Platform-specific default browser APIs** - Windows (IApplicationAssociationRegistration, User Choice), macOS (LSSharedFileList, LSRegisterURL), Linux (xdg-settings, gio)
4. **Jump List / Dock menu / Desktop actions APIs** - Windows (IJumpList), macOS (NSDockTile), Linux (desktop entry Actions)
5. **Protocol handler registration** - Windows (registry), macOS (LSRegisterURL/CFBundle), Linux (xdg-mime, .desktop files)
6. **Mozilla build system integration** - gn templates for Rust XPCOM components, cargo configuration
7. **Thread safety and main-thread dispatch** - `moz_task` usage patterns for shell service
8. **Testing strategy** - Running Rust unit tests + C++ gtests against Rust implementation
9. **Rollback mechanism design** - Build flag to force C++ implementation
10. **Telemetry integration** - Recording which implementation (Rust/C++) is active

### Research Output

**Completed** - See [research.md](./research.md) for full findings.

**Key Decisions**:
- **Windows**: Use `windows` crate (WinRT/COM) for Jump Lists, default browser, protocols
- **macOS**: Use `objc2` crate for Dock menu, default browser, protocols
- **Linux/GNOME**: Phase 1 - FFI to existing C++ `nsGNOMEShellDBusHelper`; Phase 2 - `zbus` crate
- **XPCOM Registration**: `RustXPCOMLibrary` GN template, mirrors `shell_windows` pattern
- **Thread Model**: Main-thread only via `moz_task::TaskQueue::main()`
- **Rollback**: Build flag `MOZ_RUST_SHELL_SERVICE` (default enabled)
- **Telemetry**: Scalar `browser.shell_service.implementation` (rust/cpp)

**External Dependencies Justified** (Principle IX):
| Crate | Purpose | Lines of unsafe avoided | Alternative Rejected |
|-------|---------|------------------------|---------------------|
| `windows` 0.58+ | WinRT/COM APIs | ~2000 | `winapi` - manual unsafe, no WinRT |
| `objc2` 0.6+ | ObjC runtime | ~1500 | `cocoa` - deprecated |
| `zbus` 4+ | DBus (Phase 2) | ~1000 | `dbus` - legacy; FFI bridge for Phase 1 |

---

## Phase 1: Design & Contracts

### Data Model

**Completed** - See [data-model.md](./data-model.md) for full entity definitions.

**Core Entities**:
- `ShellService` - XPCOM facade delegating to platform implementation
- `PlatformShellService` (trait) - Platform abstraction with 15 methods
- `WindowsShellService` / `MacOSShellService` / `GNOMEShellService` - Platform implementations
- `JumpListItem` / `DockMenuItem` / `DesktopAction` - Shell integration data
- `ProtocolRegistration` - Protocol handler configuration
- `ShellError` - Unified error type with `nsresult` conversion

**Key Constraints**:
- Main-thread affinity enforced via `moz_task`
- Platform implementations behind trait objects
- FFI boundaries minimized (only Linux DBus helper in Phase 1)
- Error types convert to standard XPCOM nsresult codes

### Interface Contracts

**Completed** - See [contracts/](./contracts/) for full definitions.

| File | Description |
|------|-------------|
| `nsIShellService.idl` | Core shell service interface (CID: `{...}`, ContractID: `@mozilla.org/shell/service;1`) |
| `nsIWindowsShellService.idl` | Windows-specific: User Choice, Jump List, AppUserModelID, custom protocols |
| `nsIMacOSShellService.idl` | macOS-specific: Dock menu, badge, default browser, custom protocols |
| `nsIGNOMEShellService.idl` | Linux/GNOME-specific: Desktop actions, xdg-settings, GSettings, custom protocols |
| `PlatformShellService.rs` | Rust trait for platform abstraction (15 methods, default `UnsupportedOperation`) |
| `common_types.rs` | Shared Rust types: JumpListItem, DockMenuItem, DesktopAction, ProtocolRegistration, ShellError |

**Contract Preservation**:
- All existing XPCOM interfaces preserved exactly (method signatures, attributes)
- CIDs and ContractIDs unchanged
- Category manager registrations unchanged
- Binary compatibility maintained

### Quickstart Validation Guide

**Completed** - See [quickstart.md](./quickstart.md) for full validation procedures.

**Validation Coverage**:
- Build: `./mach build browser/components/shell/rust/shell_service`
- Unit Tests: `cargo test` in shell_service
- Integration Tests: `./mach gtest ShellService` (exercises Rust via XPCOM)
- Browser Tests: `./mach mochitest browser/components/shell/test/`
- Manual Verification: Default browser, Jump List/Dock/Desktop Actions, Protocol handlers
- Telemetry Check: `browser.shell_service.implementation` = "rust"
- Rollback Test: `--disable-rust-shell-service` build flag
- Performance: Benchmark scripts for default browser check (≤50ms) and protocol launch (≤50ms overhead)

---

## Constitution Check (Post-Design Re-evaluation)

*GATE: Re-check after Phase 1 design complete.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Rust is the Target Implementation Language | ✅ PASS | Core migration objective |
| II. Preserve Existing Firefox Functionality | ✅ PASS | Spec requires 100% functional equivalence; contracts preserved |
| III. Replace Actual Implementations Rather Than Creating Wrappers | ⚠️ CONCERN | Linux DBus uses transitional FFI bridge to C++ helper (EX-004); Phase 2 must replace with pure `zbus` |
| IV. Never Unnecessarily Rewrite Existing Rust Implementations | ✅ PASS | Reuses `xpcom`, `moz_task`, `nsstring`, `nserror`, `shell_windows` crates |
| V. Never Remove Working Code Before Replacement Verified | ✅ PASS | C++ retained behind `MOZ_RUST_SHELL_SERVICE` flag; fallback verified |
| VI. Preserve Existing APIs and Compatibility Contracts | ✅ PASS | All IDL interfaces, CIDs, ContractIDs, category registrations identical |
| VII. No Placeholders, Fake Implementations, or Simulated Functionality | ⚠️ CONCERN | FFI bridge is transitional placeholder (EX-004); sunset task required |
| VIII. No Indiscriminate Mass Translation | ✅ PASS | Component-by-component (4 interfaces, 3 platforms) with ACs |
| IX. No Unnecessary Dependencies | ✅ PASS | **Resolved**: External crates justified in research.md with alternatives evaluated |
| X. No Unnecessary Architecture Changes | ✅ PASS | Trait-based abstraction mirrors existing platform-specific structure |
| XI. All Migrations Must Have Measurable Acceptance Criteria | ✅ PASS | Spec defines 11 ACs; quickstart provides verification procedures |

**Gates requiring attention**: 
- Principle III/VII: Linux DBus FFI bridge (EX-004) is a transitional wrapper/placeholder. Phase 2 task (replace FFI with pure `zbus`) must be completed before component is considered fully Rust-migrated.
- Principle IX: Resolved - see research.md for `windows`, `objc2`, `zbus` justification.

**Conditional PASS** - Implementation may proceed with Phase 1, but Phase 2 (pure `zbus`) is required for full migration verification.
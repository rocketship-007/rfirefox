---
description: "Task list for Migrate Shell Service to Rust"
---

# Tasks: Migrate Shell Service to Rust

**Input**: Design documents from `/specs/001-migrate-shell-service-rust/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Test tasks included per spec requirement FR-005 (automated regression tests), FR-006 (demonstrate Rust implementation is used)

**Organization**: Tasks grouped by user story to enable independent implementation and testing.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Exact file paths in descriptions

## Path Conventions

- **Repository root**: `/Volumes/SSD Drive/rfirefox/`
- **Component root**: `browser/components/shell/`
- **Rust component**: `browser/components/shell/rust/shell_service/`
- **Test paths**: `browser/components/shell/test/` and inline `#[cfg(test)]`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure for the Rust shell service component

- [ ] T001 Create Cargo.toml for shell_service in browser/components/shell/rust/shell_service/Cargo.toml
- [ ] T002 Create build.rs for linking against xpcomglue in browser/components/shell/rust/shell_service/build.rs
- [ ] T003 [P] Create module structure: src/lib.rs, src/common/, src/windows/, src/macos/, src/linux/, src/ffi/ in browser/components/shell/rust/shell_service/src/
- [ ] T004 Add RustXPCOMLibrary('shell_service') to browser/components/shell/moz.build
- [ ] T005 Add MOZ_RUST_SHELL_SERVICE build flag in browser/components/shell/moz.build (default enabled)
- [ ] T006 [P] Configure cargo features for platform-specific deps (windows, objc2, zbus) in Cargo.toml
- [ ] T007 [P] Add shell_service to top-level Cargo.toml workspace members

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

⚠️ **CRITICAL**: No user story work can begin until this phase is complete

### Platform Abstraction & Error Handling

- [ ] T008 Define PlatformShellService trait in browser/components/shell/rust/shell_service/src/common/traits.rs (per data-model.md PlatformShellService, contracts/PlatformShellService.rs)
- [ ] T009 Define ShellError enum with nsresult conversion in browser/components/shell/rust/shell_service/src/common/error.rs (per data-model.md ShellError, contracts/common_types.rs)
- [ ] T010 [P] Define common types: JumpListItem, DockMenuItem, DesktopAction, ProtocolRegistration in browser/components/shell/rust/shell_service/src/common/types.rs (per data-model.md, contracts/common_types.rs)
- [ ] T011 Implement PlatformShellServiceFactory and create_platform_service() in browser/components/shell/rust/shell_service/src/common/factory.rs

### XPCOM Component Registration & Main Thread Dispatch

- [ ] T012 Implement ShellService XPCOM component in browser/components/shell/rust/shell_service/src/lib.rs (implements nsIShellService, delegates to PlatformShellService per data-model.md ShellService)
- [ ] T013 Register CIDs and ContractIDs matching C++ implementation in browser/components/shell/rust/shell_service/src/lib.rs (CIDs from contracts/*.idl, ContractID @mozilla.org/shell/service;1)
- [ ] T014 Implement main-thread dispatch utilities using moz_task in browser/components/shell/rust/shell_service/src/common/dispatch.rs (per research.md Thread Safety, NFR-001/NFR-002)
- [ ] T015 Add component manifest registration in browser/components/shell/shell_service.manifest (or update existing manifest)

### Build Configuration & Rollback

- [ ] T016 Implement MOZ_RUST_SHELL_SERVICE conditional compilation in browser/components/shell/rust/shell_service/src/lib.rs (feature flag "rust_impl")
- [ ] T017 Add telemetry scalar browser.shell_service.implementation in browser/components/shell/metrics.yaml (per research.md Telemetry)
- [ ] T018 Record implementation type at startup in browser/components/shell/rust/shell_service/src/lib.rs

### FFI Bridge for Linux DBus (Transitional)

- [ ] T019 Create FFI declarations for nsGNOMEShellDBusHelper in browser/components/shell/rust/shell_service/src/ffi/gnome_dbus.rs (per research.md Phase 1 approach)
- [ ] T020 Build C++ helper as static library for FFI in browser/components/shell/moz.build (nsGNOMEShellDBusHelper.cpp/.h)

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - Default Browser Check and Registration (Priority: P1) 🎯 MVP

**Goal**: Firefox can check and set default browser status on Windows, macOS, and Linux/GNOME

**Independent Test**: Query default browser status before/after registration; verify OS reports Firefox as default for HTTP/HTTPS

### Tests for User Story 1 (Required per NFR-006, FR-001, FR-002, FR-003)

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [ ] T021 [P] [US1] Add Rust unit tests for default browser logic in browser/components/shell/rust/shell_service/src/windows/default_browser.rs #[cfg(test)]
- [ ] T022 [P] [US1] Add Rust unit tests for default browser logic in browser/components/shell/rust/shell_service/src/macos/default_browser.rs #[cfg(test)]
- [ ] T023 [P] [US1] Add Rust unit tests for default browser logic in browser/components/shell/rust/shell_service/src/linux/default_browser.rs #[cfg(test)]
- [ ] T024 [US1] Verify existing C++ gtests pass with Rust implementation: ./mach gtest WindowsDefaultBrowserTests
- [ ] T025 [US1] Add integration test for default browser registration in browser/components/shell/test/browser_default_browser.js (mochitest)
- [ ] T025a [US1] Add integration test for default browser unregistration in browser/components/shell/test/browser_unregister_default.js (mochitest)
- [ ] T025b [US1] Verify gtests for macOS/Linux default browser (if exist): ./mach gtest *ShellService*

### Windows Implementation (Default Browser)

- [ ] T026 [US1] Implement WindowsDefaultBrowser using IApplicationAssociationRegistration in browser/components/shell/rust/shell_service/src/windows/default_browser.rs (per research.md Windows APIs, data-model.md WindowsShellService)
  - Cites: data-model.md WindowsShellService.app_user_model_id, WindowsShellService.user_choice_dialog
- [ ] T027 [US1] Implement User Choice dialog via IApplicationAssociationRegistrationUI in browser/components/shell/rust/shell_service/src/windows/default_browser.rs (per FR-010, research.md)
- [ ] T028 [US1] Implement is_default_browser() for Windows in browser/components/shell/rust/shell_service/src/windows/shell_service.rs (per PlatformShellService trait, data-model.md)
- [ ] T029 [US1] Implement set_default_browser() for Windows in browser/components/shell/rust/shell_service/src/windows/shell_service.rs (per FR-001, FR-002, data-model.md)

### macOS Implementation (Default Browser)

- [ ] T030 [US1] Implement macOS default browser using LSSharedFileList in browser/components/shell/rust/shell_service/src/macos/default_browser.rs (per research.md macOS APIs, data-model.md MacOSShellService)
  - Cites: data-model.md MacOSShellService.shared_file_list
- [ ] T031 [US1] Implement is_default_browser() for macOS in browser/components/shell/rust/shell_service/src/macos/shell_service.rs
- [ ] T032 [US1] Implement set_default_browser() for macOS in browser/components/shell/rust/shell_service/src/macos/shell_service.rs

### Linux/GNOME Implementation (Default Browser)

- [ ] T033 [US1] Implement Linux default browser using xdg-settings/GSettings in browser/components/shell/rust/shell_service/src/linux/default_browser.rs (per research.md Linux APIs, data-model.md GNOMEShellService)
  - Cites: data-model.md GNOMEShellService.dbus_helper (Phase 1 FFI)
- [ ] T034 [US1] Implement is_default_browser() for Linux in browser/components/shell/rust/shell_service/src/linux/shell_service.rs
- [ ] T035 [US1] Implement set_default_browser() for Linux in browser/components/shell/rust/shell_service/src/linux/shell_service.rs

### Default Browser Unregistration Support (FR-003)

- [ ] T035a [US1] Verify OS correctly handles Firefox unregistration when another browser becomes default on Windows (per FR-003)
- [ ] T035b [US1] Verify OS correctly handles Firefox unregistration when another browser becomes default on macOS (per FR-003)
- [ ] T035c [US1] Verify OS correctly handles Firefox unregistration when another browser becomes default on Linux (per FR-003)
- [ ] T035d [US1] Add integration test for default browser change away from Firefox in browser/components/shell/test/browser_unregister_default.js (mochitest)

### Cross-Platform Integration

- [ ] T036 [US1] Wire PlatformShellService implementations into ShellService in browser/components/shell/rust/shell_service/src/lib.rs
- [ ] T037 [US1] Implement nsIShellService.isDefaultBrowser/ForWeb in browser/components/shell/rust/shell_service/src/shell_service.rs (per contracts/nsIShellService.idl)
- [ ] T038 [US1] Implement nsIShellService.setDefaultBrowser in browser/components/shell/rust/shell_service/src/shell_service.rs (per contracts/nsIShellService.idl)
- [ ] T039 [US1] Add URL validation/sanitization per SR-001 in browser/components/shell/rust/shell_service/src/common/util.rs
- [ ] T039a [US1] Verify thread-safety: all XPCOM methods execute on main thread only via moz_task::TaskQueue::main() (per FR-009, NFR-001)
- [ ] T039b [US1] Add concurrent request handling test: serialize simultaneous default browser change requests (per FR-012)
- [ ] T039c [US1] Add enterprise policy block test: verify NS_ERROR_FILE_ACCESS_DENIED when policy blocks default browser change (per FR-011, CR-005)
- [ ] T039d [US1] Add Windows ARM64 verification test (per FR-014)

**Checkpoint**: User Story 1 complete - default browser check/registration/unregistration works on all 3 platforms (AC-002, AC-003, AC-004 verified)

---

## Phase 4: User Story 2 - Shell Integration (Priority: P2)

**Goal**: Platform-native shell integration (Jump Lists, Dock menus, Desktop actions)

**Independent Test**: Verify Jump List on Windows taskbar, Dock menu on macOS, Desktop actions on GNOME

### Tests for User Story 2

- [ ] T040 [P] [US2] Add Rust unit tests for Jump List in browser/components/shell/rust/shell_service/src/windows/jump_list.rs #[cfg(test)]
- [ ] T041 [P] [US2] Add Rust unit tests for Dock menu in browser/components/shell/rust/shell_service/src/macos/dock_menu.rs #[cfg(test)]
- [ ] T042 [P] [US2] Add Rust unit tests for Desktop actions in browser/components/shell/rust/shell_service/src/linux/desktop_actions.rs #[cfg(test)]
- [ ] T043 [US2] Verify existing C++ gtests pass: ./mach gtest ShellLinkTests ./mach gtest WindowsDefaultBrowserTests ./mach gtest LimitedAccessFeatureTests ./mach gtest WindowsUIElementTests
- [ ] T043a [US2] Add mochitest for Jump List/Dock menu/Desktop actions in browser/components/shell/test/browser_shell_integration.js

### Windows: Jump List & AppUserModelID

- [ ] T044 [US2] Implement Jump List via ICustomDestinationList in browser/components/shell/rust/shell_service/src/windows/jump_list.rs (per research.md, data-model.md JumpListItem)
  - Cites: data-model.md JumpListItem.title, .action, .arguments, .icon_path, .is_separator
- [ ] T045 [US2] Implement AppUserModelID registration in browser/components/shell/rust/shell_service/src/windows/shell_service.rs (per FR-004, nsIWindowsShellService.setAppUserModelID)
- [ ] T046 [US2] Implement update_jump_list() in browser/components/shell/rust/shell_service/src/windows/shell_service.rs (per PlatformShellService trait)
- [ ] T047 [US2] Implement nsIWindowsShellService.updateJumpList in browser/components/shell/rust/shell_service/src/windows/shell_service.rs (per contracts/nsIWindowsShellService.idl)
- [ ] T048 [US2] Implement nsIWindowsShellService.setAppUserModelID in browser/components/shell/rust/shell_service/src/windows/shell_service.rs

### macOS: Dock Menu & Badge

- [ ] T049 [US2] Implement Dock menu via NSDockTile/NSMenu in browser/components/shell/rust/shell_service/src/macos/dock_menu.rs (per research.md, data-model.md DockMenuItem)
  - Cites: data-model.md DockMenuItem.title, .action, .key_equivalent, .enabled, .is_separator
- [ ] T050 [US2] Implement Dock badge via NSDockTile in browser/components/shell/rust/shell_service/src/macos/dock_menu.rs (per nsIMacOSShellService.setDockBadge)
- [ ] T051 [US2] Implement update_dock_menu() in browser/components/shell/rust/shell_service/src/macos/shell_service.rs
- [ ] T052 [US2] Implement nsIMacOSShellService.updateDockMenu in browser/components/shell/rust/shell_service/src/macos/shell_service.rs
- [ ] T053 [US2] Implement nsIMacOSShellService.setDockBadge in browser/components/shell/rust/shell_service/src/macos/shell_service.rs

### Linux/GNOME: Desktop Actions

- [ ] T054 [US2] Implement desktop entry actions generation in browser/components/shell/rust/shell_service/src/linux/desktop_actions.rs (per research.md, data-model.md DesktopAction)
  - Cites: data-model.md DesktopAction.id, .name, .exec, .icon
- [ ] T055 [US2] Implement update_desktop_actions() in browser/components/shell/rust/shell_service/src/linux/shell_service.rs (per PlatformShellService trait)
- [ ] T056 [US2] Implement nsIGNOMEShellService.updateDesktopActions in browser/components/shell/rust/shell_service/src/linux/shell_service.rs (per contracts/nsIGNOMEShellService.idl)
- [ ] T057 [US2] Implement nsIGNOMEShellService.getDesktopFilePath in browser/components/shell/rust/shell_service/src/linux/shell_service.rs

**Checkpoint**: User Story 2 complete - shell integration works on all 3 platforms (AC-005, AC-006, AC-007 verified)

---

## Phase 5: User Story 3 - Protocol Handler Registration and Launch (Priority: P2)

**Goal**: Register and handle standard web protocols (http, https) and custom firefoxurl protocol. Note: Firefox removed built-in FTP support in Firefox 90; ftp protocol registration is handled by the OS/external applications.

**Independent Test**: Invoke protocol handlers from command line/other app; verify Firefox launches with correct URL

### Tests for User Story 3

- [ ] T058 [P] [US3] Add Rust unit tests for protocol registration in browser/components/shell/rust/shell_service/src/windows/protocol_handler.rs #[cfg(test)]
- [ ] T059 [P] [US3] Add Rust unit tests for protocol registration in browser/components/shell/rust/shell_service/src/macos/protocol_handler.rs #[cfg(test)]
- [ ] T060 [P] [US3] Add Rust unit tests for protocol registration in browser/components/shell/rust/shell_service/src/linux/protocol_handler.rs #[cfg(test)]
- [ ] T061 [US3] Add mochitest for protocol handler launch in browser/components/shell/test/browser_protocol_handler.js

### Windows: Protocol Handlers

- [ ] T062 [US3] Implement protocol registration via registry in browser/components/shell/rust/shell_service/src/windows/protocol_handler.rs (per research.md Windows Protocol Registration, data-model.md ProtocolRegistration)
  - Cites: data-model.md ProtocolRegistration.protocol, .command, .description, .icon, .scope
- [ ] T063 [US3] Implement custom protocol (firefoxurl) registration in browser/components/shell/rust/shell_service/src/windows/protocol_handler.rs
- [ ] T064 [US3] Implement nsIWindowsShellService.registerCustomProtocol/unregisterCustomProtocol/isProtocolRegistered in browser/components/shell/rust/shell_service/src/windows/shell_service.rs
- [ ] T065 [US3] Implement nsIShellService.registerDefaultProtocolHandlers/unregisterDefaultProtocolHandlers in browser/components/shell/rust/shell_service/src/shell_service.rs

### macOS: Protocol Handlers

- [ ] T066 [US3] Implement protocol registration via CFBundleURLTypes/LSRegisterURL in browser/components/shell/rust/shell_service/src/macos/protocol_handler.rs
- [ ] T067 [US3] Implement nsIMacOSShellService.registerCustomProtocol/unregisterCustomProtocol in browser/components/shell/rust/shell_service/src/macos/shell_service.rs

### Linux/GNOME: Protocol Handlers

- [ ] T068 [US3] Implement protocol registration via .desktop MimeType/X-Scheme-Handler in browser/components/shell/rust/shell_service/src/linux/protocol_handler.rs
- [ ] T069 [US3] Implement nsIGNOMEShellService.registerCustomProtocol/unregisterCustomProtocol/isProtocolRegistered in browser/components/shell/rust/shell_service/src/linux/shell_service.rs

### Cross-Protocol Integration

- [ ] T070 [US3] Implement nsIShellService.openURL in browser/components/shell/rust/shell_service/src/shell_service.rs (per contracts/nsIShellService.idl)
- [ ] T071 [US3] Implement nsIShellService.getApplicationFile in browser/components/shell/rust/shell_service/src/shell_service.rs
- [ ] T072 [US3] Add URL validation/sanitization for all protocol handlers per SR-001 in browser/components/shell/rust/shell_service/src/common/util.rs
- [ ] T072a [US3] Implement nsIShellService.unregisterDefaultProtocolHandlers in browser/components/shell/rust/shell_service/src/shell_service.rs (per contracts/nsIShellService.idl - if exists; otherwise verify OS handles)
- [ ] T072b [US3] Implement unregister protocol handlers for Windows/macOS/Linux in respective platform protocol_handler.rs files (per FR-003)
- [ ] T072c [US3] Implement NSWorkspace usage for macOS openURL and protocol launch (per data-model.md MacOSShellService.workspace)

**Checkpoint**: User Story 3 complete - protocol handlers work on all 3 platforms (AC-008 verified)

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements affecting multiple user stories, validation, and cleanup

### Performance & Memory

- [ ] T073 Benchmark default browser check (target ≤50ms cached) per quickstart.md
- [ ] T074 Benchmark default browser registration (target ≤500ms) per quickstart.md
- [ ] T075 Benchmark Jump List/Dock menu update (target ≤200ms) per quickstart.md
- [ ] T076 Benchmark protocol launch overhead (target ≤50ms) per quickstart.md
- [ ] T077 Profile memory usage (target ≤10% RSS increase) per NFR-004
- [ ] T077a Establish unsafe block baseline: count and catalog all unsafe blocks across platforms (per SR-004)
- [ ] T077b Integrate performance benchmarks into CI with regression detection (threshold: >5% fails per PR-006)

### Testing & Validation

- [ ] T078 Run full gtest suite: ./mach gtest ShellService (verify 100% pass per AC-001)
- [ ] T079 Run mochitest suite: ./mach mochitest browser/components/shell/test/
- [ ] T080 Run quickstart.md validation on Windows (default browser per AC-002/AC-005, Jump List per AC-005, protocols per AC-008)
- [ ] T081 Run quickstart.md validation on macOS (default browser per AC-003, Dock menu per AC-006, protocols per AC-008)
- [ ] T082 Run quickstart.md validation on Linux/GNOME (default browser per AC-004, Desktop actions per AC-007, protocols per AC-008)
- [ ] T083 Verify telemetry: browser.shell_service.implementation = "rust" per quickstart.md (per AC-010)
- [ ] T084 Test rollback: build with --disable-rust-shell-service, verify C++ works per quickstart.md (per AC-011)
- [ ] T084a Configure cross-platform test matrix in CI: Windows 10 1809+/11, macOS 11+/12+, Ubuntu 22.04+ GNOME, Fedora 38+ GNOME (per CR-006, AC-002/AC-003/AC-004)
- [ ] T084b Verify OS security prompts appear correctly on all platforms (per SR-005)

### Security & Safety

- [ ] T085 Audit unsafe Rust blocks for soundness per SR-004
- [ ] T086 Document safety invariants for each unsafe block in code comments
- [ ] T087 Run clippy and rustsec audit on dependencies
- [ ] T088 Verify no new attack surface via FFI boundaries per SR-003
- [ ] T088a Schedule Mozilla security review for migrated component (per SC-009)

### Documentation & Cleanup

- [ ] T089 [P] Update component documentation in browser/components/shell/README.md (if exists)
- [ ] T090 [P] Add inline documentation for public APIs in Rust source
- [ ] T091 Document migration pattern for future components in docs/rfirefox-migration-pattern.md
- [ ] T091a Validate migration pattern by applying to second component (dry-run) (per SC-008)
- [ ] T092 Replace FFI bridge with pure zbus implementation (Phase 2) - sunset task for EX-004
- [ ] T093 Verify no dead code or unused imports

### Enterprise Policy Compatibility

- [ ] T094 Verify enterprise policy controls for default browser still function per CR-005
- [ ] T095 Test managed policy blocking default browser change per Edge Case 1
- [ ] T095a Verify all shell service enterprise policies (DisableSetDesktopBackground, etc.) still function

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - **BLOCKS all user stories**
- **User Story 1 (Phase 3)**: Depends on Foundational (Phase 2) - **MVP, highest priority**
- **User Story 2 (Phase 4)**: Depends on Foundational (Phase 2) - Can parallel with US1 after foundation
- **User Story 3 (Phase 5)**: Depends on Foundational (Phase 2) - Can parallel with US1/US2 after foundation
- **Polish (Phase 6)**: Depends on all desired user stories being complete

### User Story Dependencies

| Story | Priority | Depends On | Can Parallel With |
|-------|----------|------------|-------------------|
| US1 - Default Browser | P1 | Phase 2 | US2, US3 (after Phase 2) |
| US2 - Shell Integration | P2 | Phase 2 | US1, US3 |
| US3 - Protocol Handlers | P2 | Phase 2 | US1, US2 |

### Within Each User Story

- Tests (if included) MUST be written and FAIL before implementation
- Platform implementations can be done in parallel (Windows, macOS, Linux)
- Core trait methods before XPCOM interface methods
- Cross-platform integration after all platforms implemented

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel (T003, T006, T007)
- All Foundational tasks marked [P] can run in parallel (T010)
- Platform implementations within a story marked [P] can run in parallel (T026/T030/T033, T044/T049/T054, T062/T066/T068)
- Unit tests marked [P] can run in parallel
- Different user stories can be worked on in parallel after Phase 2

---

## Parallel Example: User Story 1 (Default Browser)

```bash
# Launch all platform implementations in parallel:
Task T026: Windows default_browser.rs
Task T030: macOS default_browser.rs  
Task T033: Linux default_browser.rs

# Launch all unit tests in parallel:
Task T021: Windows default_browser tests
Task T022: macOS default_browser tests
Task T023: Linux default_browser tests
```

---

## Parallel Example: User Story 2 (Shell Integration)

```bash
# Launch all platform implementations in parallel:
Task T044: Windows jump_list.rs
Task T049: macOS dock_menu.rs
Task T054: Linux desktop_actions.rs
```

---

## Parallel Example: User Story 3 (Protocol Handlers)

```bash
# Launch all platform implementations in parallel:
Task T062: Windows protocol_handler.rs
Task T066: macOS protocol_handler.rs
Task T068: Linux protocol_handler.rs
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1 (Default Browser)
4. **STOP and VALIDATE**: Test User Story 1 independently on all 3 platforms
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP!)
3. Add User Story 2 → Test independently → Deploy/Demo
4. Add User Story 3 → Test independently → Deploy/Demo
5. Each story adds value without breaking previous stories

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1 (Windows)
   - Developer B: User Story 1 (macOS)
   - Developer C: User Story 1 (Linux)
   - Then rotate to US2/US3 platforms
3. Stories complete and integrate independently

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story independently completable and testable per spec
- Verify tests fail before implementing (TDD per spec FR-005)
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Data model constraints cited from data-model.md Entity.field
- Contracts preserved from contracts/*.idl and contracts/*.rs
- Research decisions from research.md applied throughout
- Quickstart.md validation procedures used in Phase 6

## Task Count Summary

| Phase | Tasks | Parallel | User Story |
|-------|-------|----------|------------|
| Phase 1: Setup | 7 | 3 | - |
| Phase 2: Foundational | 12 | 1 | - |
| Phase 3: US1 (P1) | 27 | 3 | US1 |
| Phase 4: US2 (P2) | 18 | 3 | US2 |
| Phase 5: US3 (P2) | 21 | 3 | US3 |
| Phase 6: Polish | 31 | 2 | - |
| **Total** | **116** | **15** | **3 stories** |

**MVP Scope**: Phase 1 + Phase 2 + Phase 3 (46 tasks) = Default browser check/registration/unregistration on all platforms
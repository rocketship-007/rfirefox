# Feature Specification: Migrate Shell Service to Rust

**Feature Branch**: `001-migrate-shell-service-rust`

**Created**: 2026-12-22

**Status**: Draft

**Input**: User description: "# RFIREFOX — FIRST RUST MIGRATION

Repository: https://github.com/rocketship-007/rfirefox

## Mission

Begin the actual transformation of Firefox into a Rust-first browser.

The objective is to replace existing native implementations with genuine Rust implementations while preserving Firefox functionality.

This is the first implementation milestone, not another research project.

## 1. Select the first migration target

Inspect the relevant parts of the repository.

Read applicable AGENTS.md instructions.

Identify existing Rust implementations and their integration patterns.

Find a meaningful C or C++ production subsystem that:

- Has real production functionality.
- Has identifiable source code.
- Has understandable interfaces.
- Has testable behavior.
- Can be migrated incrementally.
- Has manageable dependencies.
- Can be integrated into the existing Firefox architecture.

Do not select an existing Rust subsystem for unnecessary rewriting.

Do not select a component solely because it is easy if it provides no meaningful migration value.

Select the best technically sound starting point.

Keep the initial investigation tightly scoped.

## 2. Feature objectives

The first migration must:

1. Preserve the original component's observable functionality.
2. Introduce an equivalent Rust implementation.
3. Integrate with Firefox's actual architecture.
4. Preserve relevant interfaces and compatibility.
5. Include automated regression tests.
6. Demonstrate that the Rust implementation is actually being used.
7. Establish a repeatable migration pattern for subsequent components.

## 3. Specification requirements

Define:

- Existing component behavior.
- Functional requirements.
- Non-functional requirements.
- Compatibility requirements.
- Security requirements.
- Performance requirements.
- Explicit exclusions.
- Acceptance criteria.
- Failure and rollback expectations.

Acceptance criteria must be measurable and testable.

## 4. Scope restrictions

This first feature must only cover one bounded subsystem.

Do not attempt to rewrite all of Gecko.

Do not rewrite SpiderMonkey, DOM, layout or other massive subsystems as a single feature.

Do not create placeholder functionality.

Do not remove the original implementation prematurely.

Do not create a migration that only wraps existing C++ and call it a Rust replacement.

## 5. First milestone

The desired result is:

A real production Firefox component migrated to Rust, integrated into the existing browser architecture and verified through relevant tests.

The migration should establish the engineering pattern for future RFIREFOX features.

Do not turn this specification into an enormous repository audit.

Make the first migration achievable.

Create the feature specification and prepare it for technical planning and implementation."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Default Browser Check and Registration (Priority: P1)

Firefox must be able to check whether it is currently the default browser on the operating system, and register itself as the default browser when the user requests it. This is a core user-facing feature that affects browser choice and user retention.

**Why this priority**: Default browser status is a primary user interaction point. Users expect Firefox to reliably report and set its default browser status across all supported platforms (Windows, macOS, Linux). Failure here directly impacts user acquisition and retention.

**Independent Test**: Can be fully tested by querying the default browser status before and after registration, and verifying the OS reports Firefox as the default handler for HTTP/HTTPS protocols.

**Acceptance Scenarios**:

1. **Given** Firefox is not the default browser, **When** the user requests to make Firefox the default, **Then** Firefox registers as the default handler for HTTP and HTTPS protocols and the OS confirms the change.
2. **Given** Firefox is already the default browser, **When** the default status is queried, **Then** the system correctly reports Firefox as the default.
3. **Given** another browser is the default, **When** Firefox checks default status, **Then** the system correctly reports that Firefox is not the default.

---

### User Story 2 - Shell Integration and Jump List / Dock Menu Support (Priority: P2)

Firefox must integrate with the operating system shell to provide platform-native features: Jump Lists on Windows (recent/frequent tasks in taskbar context menu), Dock menus on macOS, and desktop entry actions on Linux/GNOME.

**Why this priority**: Shell integration provides platform-native user experience that users expect from a first-class application. While not as critical as default browser handling, it significantly affects perceived quality and platform fit.

**Independent Test**: Can be fully tested by verifying the presence and functionality of Jump List items on Windows taskbar, Dock menu items on macOS, and desktop actions on GNOME.

**Acceptance Scenarios**:

1. **Given** Firefox is pinned to the Windows taskbar, **When** the user right-clicks the taskbar icon, **Then** a Jump List appears with expected tasks (New Window, New Private Window, etc.).
2. **Given** Firefox is in the macOS Dock, **When** the user right-clicks the Dock icon, **Then** a menu appears with expected actions.
3. **Given** Firefox is installed on GNOME, **When** the user accesses the application menu, **Then** desktop entry actions are present and functional.

---

### User Story 3 - Protocol Handler Registration and Launch (Priority: P2)

Firefox must register as the handler for web protocols (http, https, ftp) and custom protocols, and correctly launch when invoked via these protocols from external applications or the OS.

**Why this priority**: Protocol handling is fundamental to browser operation. Users expect links from email, chat, and other applications to open in Firefox when it is the default browser.

**Independent Test**: Can be fully tested by invoking protocol handlers from the command line or another application and verifying Firefox launches with the correct URL.

**Acceptance Scenarios**:

1. **Given** Firefox is registered as the HTTP handler, **When** an external application requests opening "https://example.com", **Then** Firefox launches (or activates) and navigates to the URL.
2. **Given** a custom protocol is registered, **When** the protocol is invoked, **Then** Firefox handles it according to the registered behavior.

---

### Edge Cases

- **OS denies permission to change default browser** (e.g., managed enterprise policy): Return `NS_ERROR_FILE_ACCESS_DENIED`, log failure, do not crash. Telemetry records policy block.
- **Concurrent default browser change requests**: Serialized through main thread queue (`moz_task::TaskQueue::main()`); subsequent requests wait or return `NS_ERROR_IN_PROGRESS`.
- **Protocol handler registration fails due to permissions**: Return `NS_ERROR_FILE_ACCESS_DENIED`, log failure, continue with other protocols.
- **Windows ARM64 vs x64**: Same WinRT/COM APIs used; `windows` crate handles architecture automatically. Test on both.
- **User profile locked or corrupted during default browser operations**: Return `NS_ERROR_FILE_LOCKED` or `NS_ERROR_FILE_CORRUPTED`, log, do not crash. Fallback to C++ if Rust implementation hits this.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST check whether Firefox is the current default browser for HTTP and HTTPS protocols on all supported platforms (Windows, macOS, Linux).
- **FR-002**: The system MUST register Firefox as the default browser for HTTP and HTTPS protocols when requested by the user.
- **FR-003**: The system MUST support Firefox being unregistered as the default browser for HTTP and HTTPS protocols when the user chooses another browser or on uninstall (handled by OS; no explicit XPCOM method required).
- **FR-004**: The system MUST provide platform-native shell integration: Jump Lists on Windows 10/11, Dock menus on macOS, and desktop entry actions on Linux/GNOME.
- **FR-005**: The system MUST register and handle standard web protocols (http, https) and the `firefoxurl` custom protocol. Note: Firefox removed built-in FTP support in Firefox 90; ftp protocol registration is handled by the OS/external applications.
- **FR-006**: The system MUST launch Firefox with the correct URL when invoked via protocol handlers from external applications.
- **FR-007**: The system MUST preserve all existing XPCOM interfaces (`nsIShellService`, `nsIWindowsShellService`, `nsIGNOMEShellService`, `nsIMacShellService`) without behavioral changes.
- **FR-008**: The system MUST integrate with Firefox's existing component registration and lifecycle: preserve CIDs, ContractIDs (`@mozilla.org/shell/service;1`), category manager registrations, and component manifest entries.
- **FR-009**: The system MUST provide the same thread-safety guarantees as the original implementation: all XPCOM methods execute on the main thread only (apartment-threaded model), enforced via `moz_task::TaskQueue::main()`.
- **FR-010**: The system MUST support Windows User Choice dialog integration for default browser changes on Windows 10/11.
- **FR-011**: The system MUST handle OS permission failures gracefully (e.g., managed enterprise policy blocking default browser change) by returning `NS_ERROR_FILE_ACCESS_DENIED` and logging the failure.
- **FR-012**: The system MUST handle concurrent default browser change requests by serializing them through the main thread queue.
- **FR-013**: The system MUST handle locked or corrupted profile during default browser operations by returning appropriate error codes without crashing.
- **FR-014**: The system MUST correctly handle Windows ARM64 vs x64 architectures using the same WinRT/COM APIs.

### Non-Functional Requirements

- **NFR-001**: Default browser check and registration operations MUST complete within 500ms on typical hardware (see PR-001, PR-002 for detailed breakdown).
- **NFR-002**: Shell integration updates (Jump List, Dock menu) MUST complete within 200ms (see PR-003).
- **NFR-003**: Protocol handler launch MUST add no more than 50ms overhead compared to the current implementation (see PR-003).
- **NFR-004**: The implementation MUST NOT increase memory usage by more than 10% for the shell service components (measured as RSS delta vs C++ implementation on same workload).
- **NFR-005**: The implementation MUST maintain compatibility with all currently supported Firefox platforms and versions (Windows 10 1809+/11, macOS 11+, GNOME 40+).
- **NFR-006**: The implementation MUST pass all existing shell service tests without modification (see test files in `browser/components/shell/test/gtest/`).
- **NFR-007**: The implementation MUST NOT introduce new security vulnerabilities (e.g., privilege escalation via protocol handling).

### Compatibility Requirements

- **CR-001**: All existing XPCOM interfaces MUST remain binary compatible.
- **CR-002**: Component CIDs MUST remain unchanged (nsIShellService: `{2d1a95e4-5bd8-4eeb-b0a8-c1455fd2a357}`, nsIWindowsShellService: `{fb9b59db-5a91-4e67-92b6-35e7d6e6d3fd}`, nsIGNOMEShellService: `{2ce5c803-edcd-443d-98eb-ceba86d02d13}`, nsIMacShellService: `{6732dbda-8f80-4221-8401-ac94328fa525}`).
- **CR-003**: Category manager registrations MUST remain unchanged.
- **CR-004**: Behavior on Windows 10 (1809+), Windows 11 (x64, ARM64), macOS 11+ (x64, ARM64), and GNOME 40+ MUST be preserved.
- **CR-005**: Enterprise policy controls for default browser MUST continue to function (tested via `EnterprisePoliciesEnabled` preference and `DisableSetDesktopBackground` policy).
- **CR-006**: Cross-platform test matrix MUST be configured in CI covering all target OS versions (Windows 10 1809+, Windows 11, macOS 11+, macOS 12+, Ubuntu 22.04+ GNOME, Fedora 38+ GNOME).

### Security Requirements

- **SR-001**: Protocol handler registration MUST validate and sanitize all input URLs (reject javascript:, data:, file: schemes; allow only http, https, firefoxurl).
- **SR-002**: Default browser registration MUST respect OS security prompts and user consent (Windows User Choice dialog, macOS NSWorkspace confirmation, Linux xdg-settings).
- **SR-003**: The implementation MUST NOT introduce new attack surface via FFI boundaries. FFI boundaries are: (1) Rust → C++ `nsGNOMEShellDBusHelper` (Phase 1, transitional), (2) Rust → platform APIs via `windows`/`objc2`/`zbus` crates. Each boundary MUST have input validation and error handling.
- **SR-004**: Unsafe Rust code MUST be minimized and documented with safety invariants. Each unsafe block MUST have a comment explaining the safety contract. Baseline unsafe block count MUST be established and tracked.
- **SR-005**: OS security prompt behavior MUST be verified on all platforms (Windows User Choice dialog appears, macOS NSWorkspace confirmation dialog appears, Linux xdg-settings prompt appears).

### Performance Requirements

- **PR-001**: Cold start impact of shell service initialization MUST be ≤ 10ms (measured from component constructor to first method readiness).
- **PR-002**: Default browser status query MUST be ≤ 50ms (cached, subsequent calls) / ≤ 500ms (uncached, first call or after system change) on typical hardware (Intel i7-12700 / Apple M2 / AMD Ryzen 7 7700, 16GB RAM, SSD).
- **PR-003**: Jump List / Dock menu / Desktop actions population MUST be ≤ 100ms (measured from method call to OS API return).
- **PR-004**: Protocol handler launch overhead MUST add no more than 50ms compared to C++ implementation (measured from OS protocol invocation to Firefox process start).
- **PR-005**: Memory usage MUST NOT increase by more than 10% (RSS delta measured via `about:memory` or `ps` on same workload: 10 default browser checks, 5 registrations, 10 protocol launches).
- **PR-006**: Performance benchmarks MUST be integrated into CI with regression detection (threshold: >5% regression fails).

### Explicit Exclusions

- **EX-001**: Migration of `nsIShellService` implementations for platforms other than Windows, macOS, and Linux/GNOME (e.g., KDE, other Wayland compositors) is out of scope for this first migration. Note: Current Firefox shell service does not have dedicated KDE/Wayland implementations; GNOME DBus covers the primary Linux desktop.
- **EX-002**: Migration of the Windows `nmhproxy` (Native Messaging Host proxy) is out of scope.
- **EX-003**: Migration of `WindowsDefaultBrowser` C++ class internals is out of scope if they are not directly part of the shell service XPCOM components.
- **EX-004**: Rewriting the GNOME DBus integration from scratch is out of scope for Phase 1; the existing C++ `nsGNOMEShellDBusHelper` may be called via FFI initially as a transitional measure. A Phase 2 task is required to replace the FFI bridge with a pure Rust `zbus` implementation. The FFI bridge MUST be restricted to: `getDesktopEntryStatus`, `requestInstallDynamicLauncher`, `requestUninstallDynamicLauncher`, `getGSettingsString`, `setGSettingsString`, `getArgv0`, `getGlibPrgname`. The component is NOT considered fully Rust-migrated until the FFI bridge is removed.
- **EX-005**: Changes to the Firefox frontend (browser.xhtml, preferences UI) are out of scope.

### Acceptance Criteria

| Criterion | Metric | Target |
|-----------|--------|--------|
| AC-001 | All existing shell service gtests pass | 100% pass rate |
| AC-002 | Default browser check/registration works on Windows 10/11 | Manual + automated verification |
| AC-003 | Default browser check/registration works on macOS 11+ | Manual + automated verification |
| AC-004 | Default browser check/registration works on GNOME 40+ | Manual + automated verification |
| AC-005 | Jump List appears and functions on Windows | Manual verification |
| AC-006 | Dock menu appears and functions on macOS | Manual verification |
| AC-007 | Desktop entry actions work on GNOME | Manual verification |
| AC-008 | Protocol handlers launch Firefox correctly | Automated test |
| AC-009 | No performance regression > 10% on benchmarks | Performance test suite |
| AC-010 | Rust implementation is exercised in production code paths | Code coverage + runtime verification |
| AC-011 | Original C++ implementation can be disabled without breakage | Build flag test |

### Failure and Rollback Expectations

- If the Rust implementation fails to initialize, the system MUST fall back to the C++ implementation transparently (fallback MUST complete within 100ms, logged to console).
- If any XPCOM method returns an unexpected error, the error MUST be logged (via `MOZ_LOG` or `glean`) and a safe default behavior used (return `false` for boolean checks, `NS_ERROR_FAILURE` for operations).
- A build-time flag `MOZ_RUST_SHELL_SERVICE` MUST exist to force-enable the C++ implementation for emergency rollback (default: enabled for testing).
- Telemetry MUST record which implementation (Rust vs C++) is active for monitoring via scalar `browser.shell_service.implementation` (values: "rust", "cpp", "fallback").
- If fallback occurs at runtime, telemetry MUST record the failure reason (initialization error, method error, OOM).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All existing shell service unit tests (gtests) pass with the Rust implementation enabled.
- **SC-002**: Default browser status detection and registration works correctly on Windows 10/11, macOS 11+, and GNOME 40+ as verified by automated tests.
- **SC-003**: Shell integration features (Jump Lists, Dock menus, desktop actions) function correctly on their respective platforms.
- **SC-004**: Protocol handler registration and launch works for http, https, ftp, and firefoxurl protocols.
- **SC-005**: No performance regression greater than 10% on default browser check, registration, and protocol launch operations.
- **SC-006**: Memory usage of shell service components does not increase by more than 10%.
- **SC-007**: The Rust implementation is verified to be executing in production code paths (not just linked but unused).
- **SC-008**: The migration establishes a documented, repeatable pattern for future C++ to Rust component migrations.
- **SC-009**: Zero critical or high-severity security findings in the migrated code.
- **SC-010**: The original C++ implementation can be completely disabled via build configuration without functional regression.

## Assumptions

- The existing XPCOM infrastructure (refcounting, interfaces, component manager) will be used as-is from Rust via the existing `xpcom` crate.
- Windows shell integration uses WinRT/COM APIs that are accessible via the `windows` crate.
- macOS shell integration uses Objective-C runtime interop that is accessible via the `objc2` crate.
- Linux/GNOME shell integration uses DBus via the existing C++ helper, callable via FFI.
- The Mozilla build system (gn, cargo) supports mixed C++/Rust components in the same shared library.
- Existing gtest infrastructure can test Rust implementations through the same XPCOM interfaces.
- The `moz_task` crate provides the necessary task dispatching for main-thread operations.
- No changes to the Firefox frontend or preferences system are required.
- Enterprise policy mechanisms for default browser control remain unchanged.
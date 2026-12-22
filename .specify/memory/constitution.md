<!--
Sync Impact Report
Version change: (new) → 1.0.0
Modified principles: N/A (initial constitution)
Added sections: Core Principles (11 principles), Specification-First Engineering, Migration Verification, Repository Integrity, Execution Philosophy, Governance
Removed sections: N/A
Follow-up TODOs: None
-->

# RFIREFOX Constitution

## Core Principles

### I. Rust is the Target Implementation Language
All new native implementation work MUST target Rust as the primary language. Existing C++, C, and JavaScript implementations are to be progressively replaced with Rust equivalents. Rust wrappers around existing implementations are not sufficient; actual implementation replacement is required.

### II. Preserve Existing Firefox Functionality
Every migration MUST maintain full web compatibility, performance characteristics, security guarantees, and existing browser functionality. No feature regressions are acceptable. The browser must remain fully functional throughout the migration process.

### III. Replace Actual Implementations Rather Than Creating Wrappers
Rust migrations MUST replace the actual implementation logic, not merely create Rust FFI wrappers around existing C++ or JavaScript code. The goal is to eliminate the original implementation, not add an indirection layer.

### IV. Never Unnecessarily Rewrite Existing Rust Implementations
Where Rust code already exists and functions correctly, it MUST NOT be rewritten without clear justification. Focus migration effort on non-Rust components.

### V. Never Remove Working Code Before Its Replacement Is Integrated and Verified
Legacy implementations MUST remain in the codebase until their Rust replacements are fully integrated, tested, and verified in production execution paths. No "big bang" removals.

### VI. Preserve Existing APIs and Compatibility Contracts
All public APIs, internal interfaces, and compatibility contracts MUST be preserved exactly. Migration is an implementation detail; consumers must observe no behavioral change.

### VII. No Placeholders, Fake Implementations, or Simulated Functionality
Every Rust component MUST be a complete, functional implementation. Stubs, mocks, or partial implementations that do not satisfy the full contract are prohibited in production code paths.

### VIII. No Indiscriminate Mass Translation
Migration MUST proceed component-by-component with clear acceptance criteria. Bulk automated translation without per-component verification is prohibited.

### IX. No Unnecessary Dependencies
Rust components MUST minimize external dependencies. Prefer standard library and well-established crates. Each dependency must be justified by significant complexity reduction or security benefit.

### X. No Unnecessary Architecture Changes
Migration MUST NOT introduce architectural changes beyond what is required for the Rust implementation. Refactoring for its own sake is out of scope.

### XI. All Migrations Must Have Measurable Acceptance Criteria
Every migration task MUST define specific, testable acceptance criteria including functional equivalence, test coverage, performance benchmarks, and security review outcomes. Completion is gated on criteria satisfaction.

## Specification-First Engineering

Every substantial migration MUST follow the GitHub Spec Kit methodology:

- **Constitution** for permanent engineering rules (this document)
- **Specify** for functional requirements and expected behavior
- **Plan** for architecture and technical design
- **Tasks** for dependency-ordered implementation
- **Analyze** for consistency checks
- **Implement** for actual code changes
- **Converge** for identifying remaining work

Specifications are authoritative. Implementation MUST satisfy them. No implementation work begins without a ratified specification.

## Migration Verification

A component is NOT considered migrated simply because Rust code exists. A completed migration requires:

- Actual Rust implementation (not wrappers)
- Functional equivalence to the original
- Successful integration into the Firefox build and runtime
- Relevant passing tests (unit, integration, system)
- Compatibility verification across supported platforms
- Security review by qualified reviewers
- Performance evaluation where relevant (benchmarks, profiles)
- Evidence that production execution uses the Rust implementation (not the legacy path)

Migration states are tracked as:
- **SPECIFIED** — Specification complete and approved
- **IN_PROGRESS** — Implementation underway
- **IMPLEMENTED** — Rust code complete, not yet integrated
- **INTEGRATED** — Built into Firefox, legacy path still present
- **VERIFIED** — All criteria met, legacy path removed
- **BLOCKED** — Explicit blocker with owner and resolution path

## Repository Integrity

- Follow Mozilla's AGENTS.md instructions for all development practices
- Follow Mozilla's build system (mach, gn, cargo integration) without deviation
- Respect existing architectural conventions and module boundaries
- Preserve the buildable baseline at all times; no broken builds
- Never overwrite user changes without explicit coordination
- Never reset the repository or rewrite shared history
- Never push commits without explicit authorization
- Avoid unrelated changes in migration patches
- Use focused testing before expensive full builds

## Execution Philosophy

This is an implementation project, not a research project.

- Avoid excessive documentation, unnecessary analysis, and prolonged planning
- Make independent engineering decisions when reasonable
- Investigate only what is needed to make technically sound decisions
- Every feature should move toward a working implementation
- Do not claim completion without testing
- Quality, security, and correctness take priority over speed

The ultimate goal is a maintainable, secure, high-performance, predominantly Rust Firefox browser.

## Governance

This constitution supersedes all other practices for the RFIREFOX project.

**Amendment Procedure:**
- Proposals must document the change, rationale, and migration impact
- Amendments require review by the principal architect
- Ratified amendments increment the constitution version per semantic versioning:
  - **MAJOR**: Backward-incompatible governance/principle removals or redefinitions
  - **MINOR**: New principle/section added or materially expanded guidance
  - **PATCH**: Clarifications, wording, typo fixes, non-semantic refinements
- All PRs and reviews MUST verify compliance with the current constitution
- Complexity must be justified against constitution principles
- Use SPECIFY/PLAN/TASKS workflow for runtime development guidance

**Version**: 1.0.0 | **Ratified**: 2026-12-22 | **Last Amended**: 2026-12-22
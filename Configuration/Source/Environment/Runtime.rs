//! # LibraryMountain::Environment::Runtime: runtime provider group
//!
//! ## Contract
//!
//! - Declares the `{cat}` provider modules: `TerminalProvider`, `Terminal`,
//!   `TerminalEnvironmentCollection`, `TasksProvider`, `DebugProvider`,
//!   `TestProvider`, `DiagnosticProvider`.
//! - `MUST` keep each provider at its declared module path; the module tree is
//!   the provider registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its provider.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `Common::Services::Surface::Terminal::Provider::Trait`: creates and manages integrated terminal
/// instances.
pub mod TerminalProvider;

/// Terminal sub-modules: shell integration injection and related utilities.
pub mod Terminal;

/// `TerminalEnvironmentCollection`: per-extension env-var mutations applied at
/// every PTY spawn. Backed by VS Code's `EnvironmentVariableCollection`
/// API. See `ActivateExtension.ts` for the wire calls and
/// `TerminalProvider.rs` for the spawn-time application point.
pub mod TerminalEnvironmentCollection;

/// `TasksProvider`: implements `Tasks::Trait` over the task execution and
/// provider registries.
pub mod TasksProvider;

/// `DebugProvider`: implements `Debug::Trait`.
pub mod DebugProvider;

/// `TestProvider`: implements `Testing::Trait`.
pub mod TestProvider;

/// `DiagnosticProvider`: implements `Diagnostic::Manager::Trait`.
pub mod DiagnosticProvider;

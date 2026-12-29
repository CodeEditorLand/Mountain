//! # LibraryMountain::Binary::Main::Entry: Mountain process entry point
//!
//! ## Contract
//!
//! - `Boot::Fn()`: boot sequence: single-instance claim/forward (before any
//!   environment, logging or runtime setup), env/dev-log setup, panic hook,
//!   Tokio runtime, CLI query/parse, state and workspace seeding, Echo
//!   scheduler, port/log level, Tauri builder with plugins/URI schemes/invoke
//!   handler, `Setup::Fn`, then the event loop with startup timing, deferred
//!   diagnostics and graceful shutdown. The keyring default store is selected
//!   on first secret use through
//!   `Environment::Language::SecretProvider::EnsureKeyringStore::Fn`, never in
//!   the boot prelude.
//! - `MUST` install the panic hook before building the Tokio runtime.
//! - `MUST` run `Host::SingleInstance::Startup::Claim::Fn` before
//!   `Parse::Run::Fn`.
//! - Schema index: declares the boot step leaves `Parse`, `Run`, `Setup`,
//!   `State` and `Window`, plus the `TauriInvokeGate` static allowlist wrapper
//!   and the `TauriSecurity` post-ready drift check; `Boot::Fn` delegates to
//!   the boot steps in order.
//!
//! ## Limits
//!
//! - Does not return an exit code; only CLI queries and `Shutdown::Exit::Fn`
//!   terminate the process.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Logs a lifecycle checkpoint through `dev_log!`.
#[macro_use]
pub mod TraceStep;

/// Wall-clock milliseconds at the moment `Boot::Fn()` is entered.
pub mod StartupTime;

/// The main function that orchestrates the application lifecycle.
pub mod Boot;

/// Pre-runtime prelude, CLI verb parsing and route resolution.
pub mod Parse;

/// Tauri event loop, startup timing and graceful shutdown.
pub mod Run;

/// Tauri setup hook body: services, DNS, Mist WebSocket and lifecycle setup.
pub mod Setup;

/// Static allowlist gate wrapping Tauri's generated invoke handler.
pub mod TauriInvokeGate;

/// Post-ready drift check of the compiled Tauri security table against the
/// embedded ACL/CSP.
pub mod TauriSecurity;

/// Application state, workspace seeding, scheduler and localhost port.
pub mod State;

/// Tauri builder, URI scheme protocols, plugins and invoke handler.
pub mod Window;

/// Static boot-order contract tests.
#[cfg(test)]
mod Test;

//! # LibraryMountain::Binary::Build::Support::Telemetry::Constants::Trace: the span filter
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Trace` value.
//! - Refuses a runtime override (mechanism: `env!`).
//!
//! ## Limits
//!
//! - No code in Mountain reads this constant; `IPC::DevLog::IsEnabled::Fn`
//!   reads the runtime `Trace` environment variable instead.
//! - `HydrateRuntimeEnvironment::Fn` does not copy it into the process
//!   environment; the eventual `tracing-subscriber` filter is not wired.

/// Span filter value from the compile-time `Trace` environment variable.
pub const Const:&str = env!("Trace");

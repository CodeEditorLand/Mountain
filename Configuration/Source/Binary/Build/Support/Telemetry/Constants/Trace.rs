//! # LibraryMountain::Binary::Build::Support::Telemetry::Constants::Trace: the span filter
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Trace` value, falling back to the resolved
//!   default (`""`) when the build did not set it.
//! - Refuses a runtime override (mechanism: `option_env!`).
//!
//! ## Limits
//!
//! - No code in Mountain reads this constant; `IPC::DevLog::IsEnabled::Fn`
//!   reads the runtime `Trace` environment variable instead.
//! - `HydrateRuntimeEnvironment::Fn` does not copy it into the process
//!   environment; the eventual `tracing-subscriber` filter is not wired.

/// Span filter value from the compile-time `Trace` environment variable.
pub const Const:&str = match option_env!("Trace") {

	Some(Value) => Value,

	None => "",
};

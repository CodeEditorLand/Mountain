//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment: GUI-launch environment repair
//!
//! ## Contract
//!
//! - `Begin() -> Option<Probe>`: spawns `$SHELL -ilc env` (default `/bin/zsh`)
//!   with an 800 ms deadline anchored at spawn; returns `None` on a TTY launch
//!   or spawn failure.
//! - `Probe::Finish(self)`: waits for the shell to exit; on deadline expiry it
//!   kills the child and returns without merging, otherwise it parses
//!   `Key=Value` lines and writes novel keys into `std::env`.
//! - `Fn()`: runs `Begin` then `Finish`.
//! - `MUST` replace `PATH` unconditionally and preserve every other existing
//!   environment variable.
//! - `MUST NOT` accept keys outside `[A-Za-z_][A-Za-z0-9_]*`.
//! - `MUST NOT` be called after the Tokio runtime exists (`std::env::set_var`
//!   is unsound with live threads).
//! - Refuses spawn failure, timeout, non-UTF-8 output or child-wait failure
//!   with a no-op (mechanism: `Option`/early `return`).
//!
//! ## Limits
//!
//! - Does not merge partial output when the deadline expires; it kills the
//!   child and returns.
//! - Splits each line on the first `=` and does not unquote values.
//! - Only probes `$SHELL`, falling back to `/bin/zsh` when unset.

pub mod Environment;

pub mod Launch;

pub mod State;

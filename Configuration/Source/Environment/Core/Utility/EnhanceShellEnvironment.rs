//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment: GUI-launch environment repair
//!
//! ## Contract
//!
//! - `Begin() -> Option<Probe>`: spawns `$SHELL -ilc env` (when `SHELL` is
//!   unset or empty, the first existing of `/bin/zsh`, `/bin/bash` and
//!   `/bin/sh`) with an 800 ms deadline anchored at spawn; returns `None` on a
//!   TTY launch, when no fallback shell exists, or on spawn failure. The
//!   deadline is a monotonic uptime reading from a `Hosted::Time::Clock::Clock`.
//! - `Probe::Finish(self)`: waits for the shell to exit; on deadline expiry it
//!   terminates the child tree and returns without merging, otherwise it parses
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
//!   child tree and returns.
//! - Splits each line on the first `=` and does not unquote values.
//! - Only probes `$SHELL`, falling back to the first existing POSIX shell among
//!   `/bin/zsh`, `/bin/bash` and `/bin/sh` when unset or empty; on Windows none
//!   of those exists, so `Begin` returns `None` without spawning.

pub mod Environment;

pub mod Launch;

pub mod State;

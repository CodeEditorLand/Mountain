//! # LibraryMountain::IPC::ReactorObservation::Snapshot: aggregate observation report
//!
//! ## Contract
//!
//! - `Fn()` returns the current `Report`: the routing ledger counters and
//!   retained surfaces (from `ReactorParity::Runtime` when `ReactorParity` is
//!   enabled, otherwise from the module-local ledger) plus the native
//!   notification counter, failure gap ring counters and retained failures.
//!
//! ## Limits
//!
//! - Snapshot only; recording and resetting live in `Record` and `Reset`.

use super::{Report::Report, State};

/// Snapshot the bounded native observation aggregate.
pub fn Fn() -> Report { State::Snapshot() }

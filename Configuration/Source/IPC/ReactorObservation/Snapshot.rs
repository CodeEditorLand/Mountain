//! # LibraryMountain::IPC::ReactorObservation::Snapshot: aggregate observation report
//!
//! ## Contract
//!
//! - `Fn()` returns the current `Report`: the routing ledger counters and
//!   retained surfaces (from `ReactorParity::Runtime` when `ReactorParity` is
//!   enabled, otherwise from the module-local ledger) plus the native
//!   notification counter, failure gap ring counters and retained failures.
//! - `Attributes()` returns the bounded `AttributesReport` of the latest
//!   structured observation attributes (route, fidelity, result, static
//!   implementation id and notification flag) per retained command, for OTEL
//!   span and telemetry export without separate parity tracking.
//!
//! ## Limits
//!
//! - Snapshot only; recording and resetting live in `Record` and `Reset`.
//! - The attributes snapshot retains at most 256 commands and never holds
//!   arguments, payloads, error text or secrets.

use super::{Attributes::AttributesReport, Report::Report, State};

/// Snapshot the bounded native observation aggregate.
pub fn Fn() -> Report { State::Snapshot() }

/// Snapshot the bounded per-command structured observation attributes.
pub fn Attributes() -> AttributesReport { super::Attributes::Snapshot() }

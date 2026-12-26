//! # LibraryMountain::IPC::ReactorObservation::Diagnostics: diagnostic aggregate
//!
//! ## Contract
//!
//! - `Snapshot()` returns the same `Report` as `Snapshot::Fn()`: routing ledger
//!   counters (from the shared `ReactorParity::Runtime` when available,
//!   otherwise the local ledger), the native `notifications` counter, the
//!   explicit-discard totals and retained entries (`discards`,
//!   `discard_evicted`, `discard_gaps`), the native failure gap ring counters
//!   (`failure_gaps`, `failure_evicted`) and the retained `failures`.
//! - `Attributes()` returns the same bounded `AttributesReport` as
//!   `Snapshot::Attributes()` for OTEL parity consumers.
//!
//! ## Limits
//!
//! - Read-only snapshot; the report is bounded (256 surfaces, 64 failures, 64
//!   discard gap entries) and never contains raw error text or arguments. The
//!   attributes snapshot is bounded to 256 commands.

use super::{Attributes::AttributesReport, Report::Report, State};

/// Snapshot the aggregated native and shared-runtime observation report.
pub fn Snapshot() -> Report { State::Snapshot() }

/// Snapshot the bounded per-command structured observation attributes.
pub fn Attributes() -> AttributesReport { super::Attributes::Snapshot() }

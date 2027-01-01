//! # LibraryMountain::IPC::StatusReporter::Reporter::Alert::Threshold: alert score
//!
//! ## Contract
//!
//! - `Const: f64 = 70.0`: health score below which `Reporter::Emit::Alert`
//!   raises `ipc-health-alert`.
//! - `MUST` remain the single threshold shared by `Reporter::Check::Health` and
//!   `Reporter::Emit::Alert` (mechanism: `pub(crate) const` imported by both).
//!
//! ## Limits
//!
//! - Nothing at this level: one constant; scoring and emission belong to its
//!   two readers.

/// Health score below which an `ipc-health-alert` is raised.
pub(crate) const Const: f64 = 70.0;

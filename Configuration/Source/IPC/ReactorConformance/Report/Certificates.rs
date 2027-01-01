//! # LibraryMountain::IPC::ReactorConformance::Report::Certificates: certificates of the current report
//!
//! ## Contract
//!
//! - `Fn()` returns `Report::Current().certificates()`: one certificate per
//!   `(endpoint, family)` sorted by endpoint then family.
//!
//! ## Limits
//!
//! - Shares `Report::Current()`'s once-per-process snapshot.

use Reactor::Conformance::Certificate;

/// Certificates aggregated from the current conformance report.
pub fn Fn() -> Vec<Certificate> { super::Current().certificates() }

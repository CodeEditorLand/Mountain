//! # LibraryMountain::IPC::Common::HealthStatus::SeverityLevel: severity ladder
//!
//! ## Contract
//!
//! - `HealthStatusSeverityLevelEnumType`: severity ladder `Low` < `Medium` <
//!   `High` < `Critical` (derived `Ord`), so callers compare severities with
//!   `<` / `>`.
//!
//! ## Limits
//!
//! - Carries no numeric weight; `HealthMonitor::Recalculate` owns the penalty
//!   table.

/// Severity of a health issue, ordered from `Low` to `Critical`.
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum HealthStatusSeverityLevelEnumType {
	/// Lowest severity.
	Low,

	/// Moderate severity.
	Medium,

	/// High severity.
	High,

	/// Highest severity.
	Critical,
}

use serde::{Deserialize, Serialize};

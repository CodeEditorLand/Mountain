//! # Mountain::IPC::Common::HealthStatus::SeverityLevel
//!
//! ## What this is
//!
//! Health-issue severity ladder ordered `Low` → `Medium` → `High` → `Critical`
//! (derives `Ord` so callers compare with `<`/`>`); drives the penalty applied
//! to `HealthMonitor::Struct::HealthScore`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain serializable enum.

use serde::{Deserialize, Serialize};

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum Enum {
	Low,

	Medium,

	High,

	Critical,
}

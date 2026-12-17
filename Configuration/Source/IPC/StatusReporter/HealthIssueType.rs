//! # Mountain::IPC::StatusReporter::HealthIssueType
//!
//! ## What this is
//!
//! Discriminator for `HealthIssue::Struct`: the kind of anomaly detected
//! during a health check (`HighLatency`, `MemoryPressure`, `ConnectionLoss`,
//! `QueueOverflow`, `SecurityViolation`, `PerformanceDegradation`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain serializable enum.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Enum {
	HighLatency,

	MemoryPressure,

	ConnectionLoss,

	QueueOverflow,

	SecurityViolation,

	PerformanceDegradation,
}

//! # LibraryMountain::IPC::Common::HealthStatus::HealthIssue::Description: return the description carried by the variant

impl HealthStatusHealthIssue {
	/// Return the description carried by the variant.
	pub fn Description(&self) -> &str {
		match self {
			HealthStatusHealthIssue::HighLatency(D)
			| HealthStatusHealthIssue::MemoryPressure(D)
			| HealthStatusHealthIssue::ConnectionLoss(D)
			| HealthStatusHealthIssue::QueueOverflow(D)
			| HealthStatusHealthIssue::SecurityViolation(D)
			| HealthStatusHealthIssue::PerformanceDegradation(D)
			| HealthStatusHealthIssue::Custom(D) => D,
		}
	}
}

use super::*;

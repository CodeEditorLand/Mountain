impl Enum {

	/// Return the description carried by the variant.
	pub fn Description(&self) -> &str {
		match self {
			Enum::HighLatency(D)

			| Enum::MemoryPressure(D)

			| Enum::ConnectionLoss(D)

			| Enum::QueueOverflow(D)

			| Enum::SecurityViolation(D)

			| Enum::PerformanceDegradation(D)

			| Enum::Custom(D) => D,
		}
	}
}

use super::*;

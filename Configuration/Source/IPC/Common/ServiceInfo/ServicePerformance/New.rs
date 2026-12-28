impl Struct {

	/// Build a zeroed performance snapshot.
	pub fn new() -> Self {
		Self {
			AverageResponseTimeMs:0.0,

			ErrorCount:0,

			LastUpdated:Instant::now(),

			RequestCount:0,
		}
	}
}

use super::*;

impl Struct {

	/// Duration since `last_connected`, or `None` if never connected.
	pub fn TimeSinceLastConnection(&self) -> Option<Duration> {
		self.last_connected.map(|t| t.elapsed())
	}
}

use super::*;

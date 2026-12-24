impl Struct {

	/// Reset `LastDiscovery` to now.
	pub fn MarkDiscovery(&mut self) { self.LastDiscovery = Instant::now(); }
}

use super::*;

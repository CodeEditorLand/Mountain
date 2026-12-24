use super::*;

impl Struct {

	/// Whether `DiscoveryInterval` has elapsed since `LastDiscovery`.
	pub fn ShouldDiscover(&self) -> bool {
		self.LastDiscovery.elapsed() >= self.DiscoveryInterval
	}
}

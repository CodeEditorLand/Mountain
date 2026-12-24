use super::*;

impl Struct {

	/// Build an empty registry with the given discovery interval.
	pub fn new(DiscoveryInterval:Duration) -> Self {
		Self {
			DiscoveryInterval,

			LastDiscovery:Instant::now(),

			Services:HashMap::new(),
		}
	}
}

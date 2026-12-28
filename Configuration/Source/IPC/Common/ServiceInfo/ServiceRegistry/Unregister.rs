impl Struct {

	/// Remove a service by name; stamps `LastDiscovery` only on removal.
	pub fn Unregister(&mut self, Name:&str) -> Option<ServiceInfo::Struct> {
		self.Services.remove(Name).map(|Service| {
			self.LastDiscovery = Instant::now();

			Service
		})
	}
}

use super::*;

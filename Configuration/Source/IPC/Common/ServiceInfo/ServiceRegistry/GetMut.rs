impl ServiceInfoServiceRegistryRow {
	/// Mutably borrow a service by name without stamping `LastDiscovery`.
	pub fn GetMut(
		&mut self,

		Name: &str,
	) -> Option<&mut ServiceInfo::ServiceInfoServiceInfo> {
		self.Services.get_mut(Name)
	}
}

use super::*;

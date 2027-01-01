impl ServiceInfoServiceRegistryRow {
	/// Borrow a service by name.
	pub fn Get(
		&self,

		Name: &str,
	) -> Option<&ServiceInfo::ServiceInfoServiceInfo> {
		self.Services.get(Name)
	}
}

use super::*;

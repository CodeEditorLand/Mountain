impl Struct {

	/// Insert or replace a service by name and stamp `LastDiscovery`.
	pub fn Register(&mut self, Service:ServiceInfo::Struct) {
		self.Services.insert(Service.Name.clone(), Service);

		self.LastDiscovery = Instant::now();
	}
}

use super::*;

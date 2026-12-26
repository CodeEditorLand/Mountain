impl Struct {

	/// All registered services whose `IsHealthy` returns `false`.
	pub fn UnhealthyServices(&self) -> Vec<&ServiceInfo::Struct> {
		self.Services.values().filter(|S| !S.IsHealthy()).collect()
	}
}

use super::*;

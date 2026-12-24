use super::*;

impl Struct {

	/// All registered services whose `IsHealthy` returns `true`.
	pub fn HealthyServices(&self) -> Vec<&ServiceInfo::Struct> {
		self.Services.values().filter(|S| S.IsHealthy()).collect()
	}
}

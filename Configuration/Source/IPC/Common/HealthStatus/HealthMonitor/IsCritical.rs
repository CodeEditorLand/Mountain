use super::*;

impl Struct {

	/// True when `HealthScore` is below 50.
	pub fn IsCritical(&self) -> bool { self.HealthScore < 50 }
}

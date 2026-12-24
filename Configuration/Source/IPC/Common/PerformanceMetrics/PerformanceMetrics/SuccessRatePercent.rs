use super::*;

impl Struct {

	/// `SuccessRate` expressed as a percentage.
	pub fn SuccessRatePercent(&self) -> f64 { self.SuccessRate() * 100.0 }
}

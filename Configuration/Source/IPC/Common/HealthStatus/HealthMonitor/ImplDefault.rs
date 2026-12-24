use super::*;


impl Default for Struct {
	fn default() -> Self {
		Self {
			HealthScore:100,

			Issues:Vec::new(),

			LastCheck:Instant::now(),

			RecoveryAttempts:0,
		}
	}
}

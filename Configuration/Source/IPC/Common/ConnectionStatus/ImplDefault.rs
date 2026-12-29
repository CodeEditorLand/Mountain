impl Default for Struct {
	fn default() -> Self {
		Self::With_Clock(Arc::new(Hosted::Time::System_Clock::New()))
	}
}

use super::*;

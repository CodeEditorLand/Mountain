//! # LibraryMountain::IPC::Common::ConnectionStatus::ImplDefault: `Default` for `CommonConnectionStatus`

impl Default for CommonConnectionStatus {
	fn default() -> Self {
		Self::With_Clock(Arc::new(Hosted::Time::System_Clock::System_Clock::New()))
	}
}

use super::*;

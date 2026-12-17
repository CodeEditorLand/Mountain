//! # Mountain::RunTime::Shutdown::FlushPendingOperations
//!
//! ## What this is
//!
//! Drains pending UI requests and replies to each awaiting caller with a
//! `Common::Enum::Unknown { Description: "Application shutting down" }` error
//! so they unblock cleanly.
//!
//! ## What it refuses
//!
//! - Nothing at this level: send failures on dropped receivers are ignored.

use CommonLibrary::Error::Common;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {
	/// Flushs pending operations.
	pub async fn FlushPendingOperations(&self) {
		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Flushing pending operations..."
		);

		let mut PendingRequestsGuard = self
			.Environment
			.ApplicationState
			.UI
			.PendingUserInterfaceRequest
			.lock();

		for (_RequestIdentifier, Sender) in PendingRequestsGuard.drain() {
			let _ = Sender.send(Err(Common::Enum::Unknown {
				Description:"Application shutting down".to_string(),
			}));
		}

		dev_log!(
			"lifecycle",
			"[ApplicationRunTime] Pending operations flushed"
		);
	}
}

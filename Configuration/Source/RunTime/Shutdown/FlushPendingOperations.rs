//! # LibraryMountain::RunTime::Shutdown::FlushPendingOperations: pending-request flush
//!
//! ## Contract
//!
//! - `FlushPendingOperations()`: drains the `PendingUserInterfaceRequest` map
//!   and replies to every awaiting caller with `Error_Common::Enum::Unknown`
//!   carrying `Description: "Application shutting down"`.
//!
//! ## Limits
//!
//! - Does not guarantee the awaiting caller observes the error: a send to a
//!   dropped receiver is ignored.
//! - Does not wait for callers to process the reply.

impl ApplicationRunTime {

	/// Drains pending UI requests and replies to each with a shutdown error.
	pub async fn FlushPendingOperations(&self) {
		dev_log!(
			"lifecycle",

			"[ApplicationRunTime] Flushing pending operations..."
		);

		#[cfg(not(feature = "ReactorUIState"))]
		let mut PendingRequestsGuard = self
			.Environment
			.ApplicationState
			.UI
			.PendingUserInterfaceRequest
			.lock();

		#[cfg(not(feature = "ReactorUIState"))]
		for (_RequestIdentifier, Sender) in
			std::mem::take(&mut *PendingRequestsGuard)

		{
			let _ = Sender.send(Err(Error_Common::ErrorCommon::Unknown {
				Description:"Application shutting down".to_string(),
			}));
		}

		#[cfg(feature = "ReactorUIState")]
		for RequestIdentifier in
			self.Environment.ApplicationState.UI.GetPendingRequests()

		{
			if let Some(Sender) = self
				.Environment
				.ApplicationState
				.UI
				.RemovePendingRequest(&RequestIdentifier)
				.await
			{
				let _ = Sender.send(Err(Error_Common::ErrorCommon::Unknown {
					Description:"Application shutting down".to_string(),
				}));
			}
		}

		dev_log!(
			"lifecycle",

			"[ApplicationRunTime] Pending operations flushed"
		);
	}
}

use Common::Error::Common as Error_Common;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

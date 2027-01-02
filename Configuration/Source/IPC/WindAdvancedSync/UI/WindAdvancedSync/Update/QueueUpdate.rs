//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Update::QueueUpdate: queue real-time update

impl UIWindAdvancedSync {
	/// Queue real-time update
	pub async fn QueueUpdate(
		&self,

		update: RealTimeUpdate,
	) -> Result<(), String> {
		#[cfg(not(feature = "ReactorWindSync"))]
		{
			let mut updates = M!(Locked(self.real_time_updates));

			updates.UpdateQueue.push(update);

			updates.LastBroadcast = Hosted::Time::Now_Seconds::Fn();
		}

		#[cfg(feature = "ReactorWindSync")]
		{
			self.real_time_updates.QueueUpdate(update).await;
		}

		dev_log!("ipc", "[WindAdvancedSync] Update queued");

		Ok(())
	}
}

use super::*;

impl Struct {

	/// Queue real-time update
	pub async fn QueueUpdate(
		&self,

		update:RealTimeUpdate,
	) -> Result<(), String> {
		let mut updates = M!(Locked(self.real_time_updates));

		updates.UpdateQueue.push(update);

		updates.LastBroadcast = M!(Since(SystemTime::now()));

		dev_log!("ipc", "[WindAdvancedSync] Update queued");

		Ok(())
	}
}

use super::*;

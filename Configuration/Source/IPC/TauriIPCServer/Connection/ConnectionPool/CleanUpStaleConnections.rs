//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionPool::CleanUpStaleConnections: removes handles unused for more than 300 seconds or not healthy and returns the number removed

impl ConnectionConnectionPool {
	/// Removes handles unused for more than 300 seconds or not healthy and
	/// returns the number removed.
	pub async fn CleanUpStaleConnections(&self) -> usize {
		let now = Hosted::Time::Now_Millis::Fn();

		// Stale connections are those unused for 5 minutes (300 seconds)
		let stale_threshold = Duration::from_secs(300).as_millis() as u64;

		let mut stale_ids: Vec<String> = Vec::new();

		let _ = self.ActiveConnection.scan::<String, ()>(.., |ID, Handle| {
			if now.saturating_sub(Handle.last_used) > stale_threshold
				|| !Handle.IsHealthy()
			{
				stale_ids.push(ID.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let stale_count = stale_ids.len();

		for id in stale_ids {
			self.ActiveConnection.remove(&id);
		}

		stale_count
	}
}

use super::*;

//! # LibraryMountain::IPC::TauriIPCServer::StartHealthMonitoring: per-connection
//! health tick
//!
//! ## Contract
//!
//! - `Fn(Pool:&ConnectionPool, connection_id:&str)`: spawns a Tokio task that
//!   every 30 seconds reads the handle for `connection_id`, asks
//!   `ConnectionHealthChecker::CheckConnectionHealth`, records the outcome with
//!   `ConnectionHandle::UpdateHealth` and logs when the handle is no longer
//!   healthy.
//! - `MUST` stop the task once the handle is removed from
//!   `Pool.ActiveConnection` (mechanism: `let ... else` break on the read and
//!   an `update` returning `None`).
//!
//! ## Limits
//!
//! - The checker is `ConnectionHandle::IsAlive()`: no network or file probe
//!   runs, and the task cannot revive a handle on its own.
//! - The task is detached: nothing can abort it early, and it runs until the
//!   handle leaves the pool.
//! - The first tick fires immediately rather than after 30 seconds.

/// Spawns the 30 s health monitor for `connection_id`.
pub(crate) async fn Fn(Pool: &ConnectionPool, connection_id: &str) {
	let health_checker = Pool.HealthChecker.clone();

	let active_connection = Pool.ActiveConnection.clone();

	let connection_id = connection_id.to_string();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut interval = tokio::time::interval(Duration::from_secs(30));

			loop {
				interval.tick().await;

				let checker = health_checker.lock().await;

				let Handle = active_connection
					.read(&connection_id, |_, Handle| Handle.clone());

				let Some(mut Handle) = Handle else {
					// The connection has been removed from the pool, stop
					// monitoring
					break;
				};

				let is_healthy =
					checker.CheckConnectionHealth(&mut Handle).await;

				if active_connection
					.update(&connection_id, |_, Handle| {
						Handle.UpdateHealth(is_healthy);

						if !Handle.IsHealthy() {
							dev_log!(
								"ipc",
								"Connection {} marked as unhealthy (score: {:.1})",
								Handle.id,
								Handle.health_score
							);
						}
					})
					.is_none()
				{
					// The connection has been removed from the pool, stop
					// monitoring
					break;
				}
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");
}

use std::time::Duration;

use super::super::Connection::ConnectionPool::ConnectionConnectionPool as ConnectionPool;
use crate::dev_log;

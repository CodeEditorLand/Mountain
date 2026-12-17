//! # Mountain::IPC::TauriIPCServer::StartHealthMonitoring
//!
//! ## What this is
//!
//! Body of `ConnectionPool::StartHealthMonitoring`: spawns a 30-second-interval
//! monitor that checks the connection, updates its health score and logs when
//! it turns unhealthy.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the task exits when the connection is removed from
//!   the pool.

use std::time::Duration;

use super::ConnectionPool;
use crate::dev_log;

pub(crate) async fn Fn(Pool:&ConnectionPool, connection_id:&str) {
	let health_checker = Pool.HealthChecker.clone();

	let active_connection = Pool.ActiveConnection.clone();

	let connection_id = connection_id.to_string();

	tokio::spawn(async move {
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

			let is_healthy = checker.check_connection_health(&mut Handle).await;

			let Updated =
				active_connection.update(&connection_id, |_, Handle| {
					Handle.update_health(is_healthy);

					if !Handle.is_healthy() {
						dev_log!(
							"ipc",
							"Connection {} marked as unhealthy (score: {:.1})",
							Handle.id,
							Handle.health_score
						);
					}
				});

			if Updated.is_none() {
				// The connection has been removed from the pool, stop
				// monitoring
				break;
			}
		}
	});
}

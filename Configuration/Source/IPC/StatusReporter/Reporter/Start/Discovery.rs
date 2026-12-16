//! # Reporter::Start::Discovery: spawn the discovery loop
//!
//! ## What this is
//!
//! Spawns the task that calls `Reporter::Discover::Service` once per
//! `ServiceRegistry::Struct`'s own `discovery_interval`.
//!
//! ## What it refuses
//!
//! - A read guard held across the spawn: the interval is copied out and the
//!   guard dropped before the task starts.
//! - A loop that dies on one failed pass: the error is logged and the next tick
//!   runs.

use std::time::Duration;

use crate::{
	IPC::StatusReporter::Reporter::{Clone, Discover, Struct},
	dev_log,
};

pub(crate) async fn Fn(Reporter:&Struct) -> Result<(), String> {
	dev_log!("lifecycle", "Starting periodic service discovery");

	let Registry = Reporter.service_registry.read().await;

	let Interval = Registry.discovery_interval;

	drop(Registry);

	let Reporter = Clone::Fn(Reporter);

	tokio::spawn(async move {
		let mut Interval =
			tokio::time::interval(Duration::from_millis(Interval));

		loop {
			Interval.tick().await;

			match Discover::Service::Fn(&Reporter).await {
				Ok(_) => {},

				Err(Error) => {
					dev_log!(
						"lifecycle",
						"error: [StatusReporter] Periodic service discovery \
						 failed: {}",
						Error
					);
				},
			}
		}
	});

	Ok(())
}

//! # LibraryMountain::IPC::StatusReporter::Reporter::Start::Discovery: discovery loop
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>`: copies `discovery_interval` from
//!   `service_registry`, clones the reporter and spawns a task that calls
//!   `Reporter::Discover::Service::Fn` every interval; a failed pass is logged
//!   and the loop continues.
//! - `MUST` drop the registry read guard before spawning (mechanism: explicit
//!   `drop(Registry)` before `Clone::Fn` and `tokio::spawn`).
//!
//! ## Limits
//!
//! - Returns `Ok(())` immediately and keeps no join handle; the spawned task
//!   runs until the process exits.
//! - The first tick of `tokio::time::interval` fires immediately.
//! - Interval units are milliseconds (`Duration::from_millis`).

/// Spawns the periodic service-discovery loop and returns immediately.
///
/// # Errors
/// Never returns `Err`; the `Result` matches the Tauri command call shape.
pub(crate) async fn Fn(
	Reporter: &StatusReporterReporter,
) -> Result<(), String> {
	dev_log!("lifecycle", "Starting periodic service discovery");

	let Registry = Reporter.service_registry.read().await;

	let Interval = Registry.discovery_interval;

	drop(Registry);

	let Reporter = Clone::Fn(Reporter);

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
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
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Ok(())
}

use std::time::Duration;

use crate::{
	IPC::StatusReporter::Reporter::{Clone, Discover, StatusReporterReporter},
	dev_log,
};

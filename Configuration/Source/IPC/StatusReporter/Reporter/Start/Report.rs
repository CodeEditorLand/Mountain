//! # LibraryMountain::IPC::StatusReporter::Reporter::Start::Report: spawn the emit loop
//!
//! ## Contract
//!
//! - `Fn(&Struct, u64) -> Result<(), String>`: clones a handle over the shared
//!   reporter state and spawns a task that calls `Reporter::Emit::Report` every
//!   `<Interval>` seconds.
//! - `MUST NOT` let one failed emit stop the loop: the error is logged and the
//!   next tick runs (mechanism: `match` on `Emit::Report::Fn`, `Err` arm logs).
//!
//! ## Limits
//!
//! - Always returns `Ok(())`; spawn and task failures are never reported to the
//!   caller.
//! - No shutdown handle; the task runs until the process exits.
//! - The first tick of `tokio::time::interval` fires immediately.
//! - `Interval` is in seconds (`Duration::from_secs`).
//! - Panics when called outside a Tokio runtime (`tokio::spawn`).

/// Spawns the periodic status-emit task and returns immediately.
///
/// # Errors
/// Never returns `Err`; the `Result` matches the Tauri command call shape.
pub(crate) async fn Fn(
	Reporter: &StatusReporterReporter,

	Interval: u64,
) -> Result<(), String> {
	dev_log!(
		"lifecycle",
		"[StatusReporter] Starting periodic status reporting (interval: {}s)",
		Interval
	);

	let Reporter = Clone::Fn(Reporter);

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut Interval =
				tokio::time::interval(Duration::from_secs(Interval));

			loop {
				Interval.tick().await;

				match Emit::Report::Fn(&Reporter).await {
					Ok(()) => {},

					Err(Error) => {
						dev_log!(
							"lifecycle",
							"error: [StatusReporter] Periodic reporting failed: {}",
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
	IPC::StatusReporter::Reporter::{Clone, Emit, StatusReporterReporter},
	dev_log,
};

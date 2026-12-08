//! # Reporter::Start::Report: spawn the emit loop
//!
//! ## What this is
//!
//! Spawns the task that calls `Reporter::Emit::Report` every `Interval`
//! seconds, on a second handle over the same shared state.
//!
//! ## What it refuses
//!
//! - A loop that dies on one failed emit: the error is logged and the next
//!   tick runs.

use std::time::Duration;

use crate::{
	IPC::StatusReporter::Reporter::{Clone, Emit, Struct},
	dev_log,
};

pub(crate) async fn Fn(
	Reporter:&Struct,

	Interval:u64,
) -> Result<(), String> {
	dev_log!(
		"lifecycle",
		"[StatusReporter] Starting periodic status reporting (interval: \
		 {}s)",
		Interval
	);

	let Reporter = Clone::Fn(Reporter);

	tokio::spawn(async move {
		let mut Interval = tokio::time::interval(Duration::from_secs(Interval));

		loop {
			Interval.tick().await;

			match Emit::Report::Fn(&Reporter).await {
				Ok(()) => {},

				Err(Error) => {
					dev_log!(
						"lifecycle",
						"error: [StatusReporter] Periodic reporting failed: \
						 {}",
						Error
					);
				},
			}
		}
	});

	Ok(())
}

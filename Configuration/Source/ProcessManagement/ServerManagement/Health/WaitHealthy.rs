//! # LibraryMountain::ProcessManagement::ServerManagement::Health::WaitHealthy: health polling
//!
//! ## Contract
//!
//! - `Fn(URL, Timeout) -> Result<(), String>`: polls `URL` through the shared
//!   `Hosted::Platform::Process::Supervisor::Readiness_Probe::Probe_HTTP` exchange (one HTTP GET
//!   bounded by a 1 s request timeout) every
//!   `HealthIntervalMilliseconds::Const` until a 2xx/3xx response or the
//!   timeout.
//! - The supervisor's declarative `Readiness_Probe::HTTP` uses the same
//!   `Probe_HTTP` exchange for the launched vanilla server; this helper stays
//!   the public polling API for callers that own a server URL (smoke tests).
//!
//! ## Limits
//!
//! - Returns the last probe error or `health timeout after <n>s` when the
//!   server never answers.

/// Polls `URL` until a 2xx/3xx response or the timeout.
///
/// # Errors
///
/// Returns the last probe error or `health timeout after <n>s` when the server
/// never answers.
pub async fn Fn(URL: &str, Timeout: Duration) -> Result<(), String> {
	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Deadline = Clock.Uptime().saturating_add(Timeout);

	let mut LastError = String::from("no response");

	while Clock.Uptime() < Deadline {
		match Hosted::Platform::Process::Supervisor::Readiness_Probe::Probe_HTTP(
			URL,
			Duration::from_millis(1000),
		)
		.await
		{
			Ok(()) => return Ok(()),

			Err(Error) => {
				LastError = Error;
			},
		}

		tokio::time::sleep(Duration::from_millis(
			HealthIntervalMilliseconds::Const,
		))
		.await;
	}

	Err(format!(
		"server health timeout after {}s at {} ({})",
		Timeout.as_secs(),
		URL,
		LastError
	))
}

use std::time::Duration;

use super::HealthIntervalMilliseconds;

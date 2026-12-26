//! # LibraryMountain::ProcessManagement::ServerManagement::Health::WaitHealthy: health polling
//!
//! ## Contract
//!
//! - `Fn(URL, Timeout) -> Result<(), String>`: polls `URL` until a 2xx/3xx
//!   response or the timeout.
//!
//! ## Limits
//!
//! - Returns the last request error or `health timeout after <n>s` when the
//!   server never answers; poll interval is
//!   `HealthIntervalMilliseconds::Const`.

/// Polls `URL` until a 2xx/3xx response or the timeout.
///
/// # Errors
///
/// Returns the last request error or `health timeout after <n>s` when the
/// server never answers.
pub async fn Fn(URL:&str, Timeout:Duration) -> Result<(), String> {

	let Client = reqwest::Client::builder()
		.timeout(Duration::from_millis(1000))
		.build()
		.map_err(|Error| format!("http client: {Error}"))?;

	let Deadline = Instant::now() + Timeout;

	let mut LastError = String::from("no response");

	while Instant::now() < Deadline {
		match Client.get(URL).send().await {
			Ok(Response) => {
				let Status = Response.status();

				if Status.is_success() || Status.is_redirection() {
					return Ok(());
				}

				LastError = format!("status {Status}");
			},

			Err(Error) => {
				LastError = Error.to_string();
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

use std::time::{Duration, Instant};

use super::HealthIntervalMilliseconds;

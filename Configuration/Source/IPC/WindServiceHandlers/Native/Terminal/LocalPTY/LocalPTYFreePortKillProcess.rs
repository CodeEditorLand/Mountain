//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYFreePortKillProcess: kill port holder
//!
//! ## Contract
//!
//! - `Fn(<Arguments>) -> Result<Value, String>`: reads the port from
//!   `Arguments[0]`, and on Unix kills every PID `lsof -t -i :<Port>` reports
//!   with `kill -9`, returning `null`.
//! - `MUST` treat port `0` as a no-op and return `null`.
//! - Refuses a non-Unix target by compiling the kill block out (mechanism:
//!   `#[cfg(unix)]`), returning `null`.
//!
//! ## Limits
//!
//! - Casts the argument to `u16`, so ports above 65535 wrap.
//! - Ignores `lsof` and `kill` failures; never reports whether anything was
//!   killed.
//! - Never returns `Err`.

/// Kills processes holding the TCP port in `Arguments[0]` on Unix; returns
/// `null`.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Port = ArgU64(&Arguments, 0) as u16;

	if Port > 0 {
		#[cfg(unix)]
		{
			match Hosted::Process::Run::Await(
				&Hosted::Process::Specification::New("lsof").With_Arguments([
					String::from("-t"),

					String::from("-i"),

					format!(":{}", Port),
				]),

				&Hosted::Process::Cancellation::New(),
			)
			.await
			{
				Ok(O) => {
					let PIDs = O.Stdout.Text();

					for PID in PIDs.split_whitespace() {
						match PID.parse::<u32>() {
							Ok(P) => {
								// swallow-policy: justified: cleanup kill of a
								// stale local PTY process; a failed kill is an
								// expected failure
								let _ = Hosted::Process::Run::Await(
									&Hosted::Process::Specification::New(
										"kill",
									)
									.With_Arguments([
										String::from("-9"),

										P.to_string(),
									]),

									&Hosted::Process::Cancellation::New(),
								)
								.await;
							},

							Err(_) => {},
						}
					}
				},

				Err(_) => {},
			}
		}
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:LocalPTYFreePortKillProcess",
		),
	)
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgU64::Fn as ArgU64;

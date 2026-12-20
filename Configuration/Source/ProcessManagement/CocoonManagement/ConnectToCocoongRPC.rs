//! # Mountain::ProcessManagement::CocoonManagement::ConnectToCocoongRPC: Cocoon gRPC connect loop
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier: &str, ChildProcess: &mut Child) -> Result<(),
//!   Error_Common::Enum>`: dials `127.0.0.1:<CocoonGRPCPort>` via
//!   `Vine::Client::ConnectToSideCar` with exponential backoff from
//!   `GRPCConnectInitialMilliseconds` (200 ms) to
//!   `GRPCConnectMaxDelayMilliseconds` (2 s) within
//!   `GRPCConnectBudgetMilliseconds` (30 s).
//! - `MUST` abort retrying when `ChildProcess.try_wait()` reports exit.
//! - Refuses a child that exited with `IPCError` naming the exit code
//!   (mechanism: `try_wait` match + `Result`); refuses budget exhaustion with
//!   `IPCError` naming address, attempts and elapsed ms (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not kill a hung child that stays alive but never listens.
//! - `try_wait` errors are logged and retrying continues.
//! - Does not enforce a per-attempt timeout beyond the outer connect call and
//!   the budget check after each failure.

use std::time::Duration;

use Common::Error::Common as Error_Common;
use tokio::{process::Child, time::sleep};

/// Connects to the Cocoon gRPC server with exponential backoff, aborting early
/// when the child process exits.
///
/// # Errors
///
/// Returns `IPCError` when the child exits before connecting or when the retry
/// budget is exhausted.
pub(crate) async fn Fn(
	SideCarIdentifier:&str,

	ChildProcess:&mut Child,
) -> Result<(), Error_Common::Enum> {
	// Establish the Vine connection to Cocoon with exponential backoff and
	// child-exit detection. Initial delay, ceiling and total budget come from
	// the `CocoonManagement` constants; `try_wait` aborts early when Node
	// exits so the real failure is reported instead of a generic refusal.
	let gRPCAddress = format!("127.0.0.1:{}", super::CocoonGRPCPort);

	dev_log!(
		"cocoon",
		"[CocoonManagement] Connecting to Cocoon gRPC at {} (exponential \
		 backoff, budget={}ms)...",
		gRPCAddress,
		super::GRPCConnectBudgetMilliseconds
	);

	let ConnectStart = tokio::time::Instant::now();

	let mut CurrentDelayMs:u64 = super::GRPCConnectInitialMilliseconds;

	let mut ConnectAttempt = 0u32;

	loop {
		ConnectAttempt += 1;

		dev_log!(
			"grpc",
			"connecting to Cocoon at {} (attempt {}, elapsed={}ms)",
			gRPCAddress,
			ConnectAttempt,
			ConnectStart.elapsed().as_millis()
		);

		match Vine::Client::ConnectToSideCar::Fn(
			SideCarIdentifier.to_string(),
			gRPCAddress.clone(),
		)
		.await
		{
			Ok(()) => {
				dev_log!(
					"grpc",
					"connected to Cocoon on attempt {} (elapsed={}ms)",
					ConnectAttempt,
					ConnectStart.elapsed().as_millis()
				);

				break;
			},

			Err(Error) => {
				// Check if the Node child has already died. If yes,
				// there is no point waiting any longer - report the
				// real exit status so the dev log points at the real
				// failure (import error, crash, oom kill) instead of
				// the abstract "connect refused" message.
				match ChildProcess.try_wait() {
					Ok(Some(ExitStatus)) => {
						let ExitCode = ExitStatus.code().unwrap_or(-1);

						dev_log!(
							"grpc",
							"attempt {} aborted: Cocoon Node process exited \
							 with code={} after {}ms - stderr above (if any) \
							 explains why",
							ConnectAttempt,
							ExitCode,
							ConnectStart.elapsed().as_millis()
						);

						return Err(Error_Common::Enum::IPCError {
							Description:format!(
								"Cocoon spawned but exited with code {} \
								 before Mountain could connect. See \
								 `[DEV:COCOON] warn: [Cocoon stderr] ...` \
								 lines above for the Node-side error - \
								 typically a missing bundle (\"Cannot find \
								 module ...\") or an ESM/CJS import drift \
								 after a partial build.",
								ExitCode
							),
						});
					},

					Ok(None) => { /* still running, keep trying */ },

					Err(WaitErr) => {
						// try_wait() itself failed; this is rare
						// (would imply a kernel-level issue). Surface
						// it but keep trying - the dial may still
						// succeed on the next attempt.
						dev_log!(
							"grpc",
							"warn: try_wait on Cocoon child failed: {} \
							 (continuing)",
							WaitErr
						);
					},
				}

				let Elapsed = ConnectStart.elapsed().as_millis() as u64;

				if Elapsed >= super::GRPCConnectBudgetMilliseconds {
					dev_log!(
						"grpc",
						"attempt {} timed out (budget {}ms exhausted): {}",
						ConnectAttempt,
						super::GRPCConnectBudgetMilliseconds,
						Error
					);

					return Err(Error_Common::Enum::IPCError {
						Description:format!(
							"Failed to connect to Cocoon gRPC at {} after {} \
							 attempts over {}ms: {} (is Cocoon running? check \
							 `[DEV:COCOON]` log lines for stderr, or re-run \
							 with the debug-electron build profile if the \
							 bundle is stale)",
							gRPCAddress,
							ConnectAttempt,
							super::GRPCConnectBudgetMilliseconds,
							Error
						),
					});
				}

				dev_log!(
					"grpc",
					"attempt {} pending (Cocoon still booting): {}, backing \
					 off {}ms",
					ConnectAttempt,
					Error,
					CurrentDelayMs
				);

				sleep(Duration::from_millis(CurrentDelayMs)).await;

				// Exponential ramp up to the configured ceiling; doubling
				// bounds the wait on cold boot.
				CurrentDelayMs = (CurrentDelayMs * 2)
					.min(super::GRPCConnectMaxDelayMilliseconds);
			},
		}
	}

	Ok(())
}

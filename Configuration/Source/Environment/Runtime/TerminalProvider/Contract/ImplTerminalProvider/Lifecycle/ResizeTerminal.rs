//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::ResizeTerminal: resizes the terminal's PTY to `Columns` x `Rows`

/// Resizes the terminal's PTY to `Columns` x `Rows`.
///
/// # Errors
///
/// Returns `InvalidArgument` when `Columns` or `Rows` is zero, and
/// `IPCError` when the terminal or its PTY master is missing or the resize
/// fails.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	TerminalID: u64,

	Columns: u16,

	Rows: u16,
) -> Result<(), Error_Common::ErrorCommon> {
	if Columns == 0 || Rows == 0 {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Columns/Rows".to_string(),
			Reason: format!(
				"Columns and Rows must be ≥ 1 (got {}×{})",
				Columns, Rows
			),
		});
	}

	if IsExtensionTerminal(TerminalID) {
		let IPCProvider: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		SendCocoonNotification(
			&IPCProvider,
			"$acceptProcessResize",
			json!([TerminalID, Columns, Rows]),
		)
		.await;

		SendCocoonNotification(
			&IPCProvider,
			"$acceptTerminalDimensions",
			json!([TerminalID, Columns, Rows]),
		)
		.await;

		return Ok(());
	}

	// Pull the shared master-PTY handle out of the state lock before
	// touching it so we never hold the outer terminals map while
	// performing IO.
	let MasterOption = Environment
		.ApplicationState
		.Feature
		.Terminals
		.ReadTerminal(TerminalID, |Terminal| Terminal.PTYMaster.clone())
		.flatten();

	let Master = MasterOption.ok_or_else(|| {
		Error_Common::ErrorCommon::IPCError {
			Description: format!(
				"Terminal with ID {} not found or has no PTY master \
				 handle.",
				TerminalID
			),
		}
	})?;

	let Size = PtySize {
		cols: Columns,
		pixel_height: 0,
		pixel_width: 0,
		rows: Rows,
	};

	// Method resolution walks through MutexGuard → Box → dyn MasterPty,
	// so `Guard.resize(...)` dispatches straight to the trait impl. Keep
	// the call inside `spawn_blocking` even though portable-pty's resize
	// is nominally fast - SIGWINCH delivery can stall briefly when the
	// child shell is ptrace-frozen or mid-syscall.
	Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		move || {
			Master.lock().resize(Size).map_err(|Error| Error.to_string())
		},
	)
	.await
	.await
	.map_err(|Error| {
		Error_Common::ErrorCommon::IPCError {
			Description: format!("resize join error: {}", Error),
		}
	})?
	.map_err(|Error| {
		Error_Common::ErrorCommon::IPCError {
			Description: format!("PTY resize failed: {}", Error),
		}
	})?;

	dev_log!(
		"terminal",
		"[TerminalProvider] Resized terminal ID {} to {}×{}",
		TerminalID,
		Columns,
		Rows
	);

	// Keep the last dimensions on the terminal state so reattach replay
	// and cross-session revival restore output at the live size.
	if let Some(mut Updated) = Environment
		.ApplicationState
		.Feature
		.Terminals
		.ReadTerminal(TerminalID, Clone::clone)
	{
		Updated.Columns = Columns;

		Updated.Rows = Rows;

		#[cfg(not(feature = "ReactorTerminalState"))]
		Environment.ApplicationState
			.Feature
			.Terminals
			.AddOrUpdate(TerminalID, Updated);

		#[cfg(feature = "ReactorTerminalState")]
		Environment.ApplicationState
			.Feature
			.Terminals
			.AddOrUpdate(TerminalID, Updated)
			.await;
	}

	Ok(())
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
};
use portable_pty::{MasterPty, PtySize};
use serde_json::json;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::Environment::Runtime::TerminalProvider::Extensions::IsExtensionTerminal::Fn as IsExtensionTerminal;
use crate::Environment::Runtime::TerminalProvider::Profiles::Default::SendCocoonNotification::Fn as SendCocoonNotification;
use crate::dev_log;

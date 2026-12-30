//! # LibraryMountain::IPC::ReactorCommands::Runtime::Dispatch: completion-driven dispatch
//!
//! ## Contract
//!
//! - `Fn(command, context)` MUST spawn the existing-handler execution on Tokio,
//!   send `FileProactor::Completion::Struct { wire, outcome, reply }` into the
//!   bounded proactor mailbox and await the oneshot reply fulfilled by the
//!   proactor's `completed` hook.
//! - If the mailbox is closed, the completion's reply is fulfilled directly
//!   with the handler outcome so no caller hangs.
//!
//! ## Limits
//!
//! - Backpressure is the bounded mailbox (`Capacity::Const`): `send` waits for
//!   capacity, so a saturated proactor delays new completions rather than
//!   dropping them.

/// Runs `command` asynchronously and returns the proactor-delivered outcome.
///
/// # Errors
///
/// Returns the handler error unchanged, or an error when the reply channel is
/// dropped without a completion.
pub async fn Fn(
	command:Command::Enum,

	context:ExecutionContext::Struct,
) -> Result<Value, String> {
	let wire = command.wire();

	let handle = Handle::Fn();

	let (Reply, Response) = oneshot::channel::<Result<Value, String>>();

	Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
		if let Err(Error) = handle
			.send(Completion::Struct {
				wire,
				outcome:Execute::Fn(command, context).await,
				reply:Reply,
			})
			.await
		{
			let Completion::Struct { outcome, reply, .. } = Error.0;

			let _ = reply.send(outcome);
		}
	}).expect("Hosted::Execution spawn requires a Tokio runtime");

	Response
		.await
		.map_err(|_| format!("{}: reactor completion dropped", wire))?
}

use serde_json::Value;
use tokio::sync::oneshot;

use super::{
	super::{Command, ExecutionContext, FileProactor::Completion},
	Execute,
	Handle,
};

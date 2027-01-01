//! # LibraryMountain::IPC::CommandRuntime::Runtime::Dispatch: completion-driven dispatch
//!
//! ## Contract
//!
//! - `Fn(command, context)` MUST spawn the execution on Tokio, send
//!   `Proactor::Completion::Struct { wire, outcome, reply }` into the bounded
//!   proactor mailbox and await the oneshot reply fulfilled by the proactor's
//!   `completed` hook.
//! - If the mailbox is closed, the completion's reply is fulfilled directly
//!   with the handler outcome so no caller hangs.
//!
//! ## Limits
//!
//! - Backpressure is the bounded mailbox (`Capacity::Const`): `send` waits for
//!   capacity, so a saturated proactor delays new completions rather than
//!   dropping them.

/// Runs `Decoded` asynchronously and returns the proactor-delivered outcome.
///
/// # Errors
///
/// Returns the handler error unchanged, or an error when the reply channel is
/// dropped without a completion.
pub async fn Fn<C: Command::Trait>(
	Decoded: C,

	Context: ExecutionContext::Struct,
) -> Result<Value, String> {
	let Wire = Decoded.Wire_Of();

	let Handle = Handle::Fn();

	let (Reply, Response) = oneshot::channel::<Result<Value, String>>();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			if let Err(Error) = Handle
				.send(Completion::Struct {
					wire: Wire,
					outcome: Decoded.Execute(Context).await,
					reply: Reply,
				})
				.await
			{
				let Completion::Struct { outcome, reply, .. } = Error.0;

				let _ = reply.send(outcome);
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Response
		.await
		.map_err(|_| format!("{}: reactor completion dropped", Wire))?
}

use serde_json::Value;
use tokio::sync::oneshot;

use super::{
	super::{Command, ExecutionContext, Proactor::Completion},
	Handle,
};

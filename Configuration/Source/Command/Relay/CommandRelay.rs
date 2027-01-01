//! # LibraryMountain::Command::Relay::CommandRelay: the UI-side command bridge trait
//!
//! ## Contract
//!
//! - `RelayCommandRelay` declares `Execute(&self, ID, Args) -> Result<(),
//!   String>` (fire-and-forget) and `ExecuteAwait(&self, ID, Args) ->
//!   Result<Value, String>` (request/reply): both hand a command id and JSON
//!   arguments to whichever surface owns it; implementors own the transport and
//!   callers own the id.
//!
//! ## Limits
//!
//! - Does not implement any command itself; implementors own the transport and
//!   callers own the id.

/// A composition's ability to execute a command id on its UI side.
///
/// Implementors own the transport. Callers own the id.
#[async_trait]
pub trait RelayCommandRelay: Send + Sync {
	/// Hands `ID`, with `Args`, to whichever surface owns it.
	///
	/// # Errors
	///
	/// Returns an error string when the surface cannot accept the command.
	fn Execute(&self, ID: &str, Args: Value) -> Result<(), String>;

	/// Hands `ID`, with `Args`, to whichever surface owns it and awaits the
	/// command's result through the shared pending-UI-request channel.
	///
	/// # Errors
	///
	/// Returns an error string when the surface cannot accept the command,
	/// the application state is unavailable, the response channel closes or
	/// the reply times out.
	async fn ExecuteAwait(
		&self,

		ID: &str,

		Args: Value,
	) -> Result<Value, String>;
}

use async_trait::async_trait;
use serde_json::Value;

//! # LibraryMountain::IPC::ReactorCommands::Dispatch::Try: decode-and-dispatch fast path
//!
//! ## Contract
//!
//! - `Fn(wire, arguments) -> Option<Result<Value, String>>`:
//!   - supported wire with valid arguments -> `Some(dispatch(command).await)`;
//!   - unsupported wire -> `None` so the caller keeps the existing path;
//!   - decode/validation failure -> `Some(Err(error))` without dispatching.
//!
//! ## Limits
//!
//! - A malformed request for a supported wire is answered with `Some(Err(..))`
//!   and never falls through to a second handler.

/// Attempts the descriptor-backed dispatch for `Wire`.
pub async fn Fn(
	Wire:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Decode::Fn::Fn(Wire, Arguments) {
		Ok(Some(Command)) => Some(Runtime::Dispatch::Fn(Command).await),

		Ok(None) => None,

		Err(Error) => Some(Err(Error)),
	}
}

use serde_json::Value;

use super::super::{Decode, Runtime};

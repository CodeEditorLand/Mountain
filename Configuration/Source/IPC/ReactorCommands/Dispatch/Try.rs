//! # LibraryMountain::IPC::ReactorCommands::Dispatch::Try: decode-and-dispatch fast path
//!
//! ## Contract
//!
//! - `Fn(wire, arguments)` is `TryWithPlan::Fn(wire, arguments,
//!   Plan::Current::Fn())`:
//!   - a wire whose capability resolves to `Route::Native` with valid arguments
//!     -> `Some(dispatch(command).await)`;
//!   - a wire whose capability is missing and declares `Fallback::Legacy` ->
//!     `None` so the caller keeps the existing legacy path;
//!   - a wire whose capability is missing and declares `Fallback::Unavailable`
//!     -> `Some(Err(..))` with a structured message naming the wire and
//!     capability;
//!   - an unsupported wire -> `None`;
//!   - decode/validation failure -> `Some(Err(error))` without dispatching.
//!
//! ## Limits
//!
//! - A malformed request for a `Route::Native` wire is answered with
//!   `Some(Err(..))` and never falls through to a second handler.
//! - Only the descriptor-backed context-free file wires are intercepted;
//!   overloaded wires (`file:read`, `file:write`) and runtime-context wires
//!   (`file:delete`, `file:rename`, `file:mkdir`, `file:copy`,
//!   `file:cloneFile`, `file:readBinary`, `file:writeBinary`) return `None` and
//!   stay on the default dispatcher.
//! - When a capability is missing and its fallback is `Legacy`, `None` is
//!   returned before decoding, so a missing implementation can never run the
//!   native handler.

/// Attempts the descriptor-backed dispatch for `Wire` under the default plan.
pub async fn Fn(
	Wire:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	TryWithPlan::Fn(Wire, Arguments, Current::Fn()).await
}

use serde_json::Value;

use super::{super::Plan::Current, TryWithPlan};

//! # LibraryMountain::IPC::CommandRuntime::Dispatch::Try: decode-and-dispatch fast path
//!
//! ## Contract
//!
//! - `Fn::<S>(wire, arguments)` is `TryWithPlan::Fn::<S>(wire, arguments,
//!   Plan::Current::Fn::<S>())`: a `Route::Native` wire admitted by slice `S`
//!   with valid arguments dispatches through `Runtime::Dispatch::Fn`; a missing
//!   capability declaring `Fallback::Legacy` returns `None`;
//!   `Fallback::Unavailable` returns a structured `Some(Err(..))` naming the
//!   wire and capability; an unsupported wire returns `None`; a
//!   decode/validation failure returns `Some(Err(error))` without dispatching.
//!
//! ## Limits
//!
//! - A malformed request for a `Route::Native` wire admitted by slice `S` is
//!   answered with `Some(Err(..))` and never falls through to a second handler.
//! - When a capability is missing and its fallback is `Legacy`, `None` is
//!   returned before decoding, so a missing implementation can never run the
//!   native handler.

/// Attempts the descriptor-backed dispatch for `Wire` under the default plan.
pub async fn Fn<S: Slice::Trait>(
	Wire: &str,

	Arguments: &[Value],
) -> Option<Result<Value, String>> {
	TryWithPlan::Fn::<S>(Wire, Arguments, Current::Fn::<S>()).await
}

use serde_json::Value;

use super::{
	super::{Plan::Current, Slice},
	TryWithPlan,
};

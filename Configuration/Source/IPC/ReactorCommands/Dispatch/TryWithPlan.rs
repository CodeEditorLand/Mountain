//! # LibraryMountain::IPC::ReactorCommands::Dispatch::TryWithPlan: plan-gated decode-and-dispatch fast path
//!
//! ## Contract
//!
//! - `Fn(wire, arguments, plan) -> Option<Result<Value, String>>` is
//!   `TryWithContext::Fn(wire, arguments, plan,
//!   &ExecutionContext::Struct::Detached())`: it looks up the descriptor for
//!   `wire` and consults `plan.resolve(descriptor.capability)` before decoding
//!   or executing anything:
//!   - `Route::Native` -> decode and dispatch through `Runtime::Dispatch::Fn`
//!     in detached mode exactly like `Dispatch::Try::Fn`;
//!   - `Route::Legacy` -> `None`, so the caller's existing legacy dispatcher
//!     handles the wire unchanged;
//!   - `Route::Unavailable` -> `Some(Err(..))` with a structured message naming
//!     the wire and capability; the native handler is never executed;
//!   - `Route::Degraded` -> `Some(Err(..))` naming the wire and capability
//!     because no degraded handler is registered in this slice;
//!   - a capability absent from the plan (`None`) or an unknown wire -> `None`.
//! - Decode/validation failures on a `Route::Native` wire return
//!   `Some(Err(error))` without dispatching, matching `Dispatch::Try::Fn`.
//!
//! ## Limits
//!
//! - Only `Fallback::Legacy` has a callable alternative in this slice;
//!   `Fallback::Degraded` is resolved by the plan but has no registered
//!   alternate handler yet, and `Fallback::Unavailable` is a structured error
//!   rather than a fallback implementation.
//! - The plan only gates descriptor-backed wires; overloaded wires and
//!   runtime-only managed wires are not in the table and stay on the default
//!   dispatcher.

/// Attempts descriptor-backed dispatch for `Wire` under `Plan` in detached
/// mode.
pub async fn Fn(
	Wire:&str,

	Arguments:&[Value],

	Plan:&Reactor::Capability::Plan,
) -> Option<Result<Value, String>> {

	super::TryWithContext::Fn(
		Wire,

		Arguments,

		Plan,

		&super::super::ExecutionContext::Struct::Detached(),
	)
	.await
}

use serde_json::Value;

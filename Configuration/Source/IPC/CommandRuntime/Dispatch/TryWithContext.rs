//! # LibraryMountain::IPC::CommandRuntime::Dispatch::TryWithContext: context-threaded fast path
//!
//! ## Contract
//!
//! - `Fn::<S>(wire, arguments, plan, context)` looks up the descriptor in slice
//!   `S`'s table and consults `plan.resolve(descriptor.capability)` before
//!   decoding or executing anything:
//!   - `Route::Native` -> admitted only when `S::Admits(descriptor.context,
//!     context)` holds; then `Decode::Fn::Fn::<S>` builds the typed command and
//!     `Runtime::Dispatch::Fn` runs it through the bounded proactor. A decode
//!     error answers `Some(Err(error))` without dispatching;
//!   - `Route::Legacy` or an unplanned capability -> `None` before decoding or
//!     consulting the context, so the caller keeps the existing dispatcher;
//!   - `Route::Unavailable` -> `Some(Err(..))` naming the wire and capability;
//!   - `Route::Degraded` -> `Some(Err(..))` naming the wire and capability
//!     because no degraded handler is registered;
//!   - an unknown wire -> `None`.
//!
//! ## Limits
//!
//! - The context gate is slice-specific (`Slice::Enum::Admits`): the file slice
//!   admits detached contexts and executes mutating commands through its
//!   detached filesystem fallback; the domain slice returns `None` for every
//!   row whose descriptor context need the carried context does not satisfy.
//! - The context is consulted only after a successful capability resolution and
//!   before decode.

/// Attempts descriptor-backed dispatch for `Wire` under `Plan` and `Context`.
pub async fn Fn<S: Slice::Trait>(
	Wire: &str,

	Arguments: &[Value],

	Plan: &Reactor::Capability::Plan::Plan,

	Context: &super::super::ExecutionContext::Struct,
) -> Option<Result<Value, String>> {
	let Descriptor = S::Selector.Find(Wire)?;

	match Plan.resolve(Descriptor.capability) {
		Some(Route::Native) => {
			if !S::Admits(Descriptor.context, Context) {
				return None;
			}

			match super::super::Decode::Fn::Fn::<S>(Wire, Arguments) {
				Ok(Some(Command)) => {
					Some(
						super::super::Runtime::Dispatch::Fn(
							Command,
							Context.clone(),
						)
						.await,
					)
				},

				Ok(None) => None,

				Err(Error) => Some(Err(Error)),
			}
		},

		Some(Route::Unavailable) => {
			Some(Err(format!(
				"{}: capability {} unavailable in the current reactor plan",
				Descriptor.wire,
				Descriptor.capability.as_str()
			)))
		},

		Some(Route::Degraded) => {
			Some(Err(format!(
				"{}: degraded fallback for capability {} is not registered",
				Descriptor.wire,
				Descriptor.capability.as_str()
			)))
		},

		Some(Route::Legacy) | None => None,
	}
}

use serde_json::Value;
use Reactor::Capability::Route::Route;

use super::super::Slice;
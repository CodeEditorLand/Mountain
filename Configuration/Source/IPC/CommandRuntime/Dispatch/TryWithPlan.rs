//! # LibraryMountain::IPC::CommandRuntime::Dispatch::TryWithPlan: plan-gated decode-and-dispatch fast path
//!
//! ## Contract
//!
//! - `Fn::<S>(wire, arguments, plan)` is `TryWithContext::Fn::<S>(wire,
//!   arguments, plan, &ExecutionContext::Struct::Detached())`: it looks up the
//!   descriptor in slice `S`'s table and consults
//!   `plan.resolve(descriptor.capability)` before decoding or executing.
//! - `Route::Native` rows admitted by slice `S` in detached mode decode and
//!   dispatch through `Runtime::Dispatch::Fn`; `Route::Legacy`, an unplanned
//!   capability or an unknown wire returns `None`; `Route::Unavailable` and
//!   `Route::Degraded` return the structured errors of `TryWithContext`.
//!
//! ## Limits
//!
//! - Only `Fallback::Legacy` has a callable alternative in this slice;
//!   `Fallback::Degraded` is resolved by the plan but has no registered
//!   alternate handler, and `Fallback::Unavailable` is a structured error.
//! - Domain rows whose descriptor context need is not `Detached` return `None`
//!   from this detached entry; use `TryWithContext::Fn` with an
//!   `ExecutionContext::Struct::Create` context to run them natively.

/// Attempts descriptor-backed dispatch for `Wire` under `Plan` in detached
/// mode.
pub async fn Fn<S: Slice::Trait>(
	Wire: &str,

	Arguments: &[Value],

	Plan: &Reactor::Capability::Plan::Plan,
) -> Option<Result<Value, String>> {
	super::TryWithContext::Fn::<S>(
		Wire,
		Arguments,
		Plan,
		&super::super::ExecutionContext::Struct::Detached(),
	)
	.await
}

use serde_json::Value;

use super::super::Slice;
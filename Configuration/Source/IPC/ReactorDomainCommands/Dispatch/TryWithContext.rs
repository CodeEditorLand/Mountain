//! # LibraryMountain::IPC::ReactorDomainCommands::Dispatch::TryWithContext: context-threaded fast path
//!
//! ## Contract
//!
//! - `Fn(wire, arguments, plan, context) -> Option<Result<Value, String>>`
//!   follows the same capability gate as `Dispatch::TryWithPlan::Fn`, then
//!   dispatches through `Runtime::Dispatch::Fn(command, context)`.
//! - A wire whose capability resolves to `Route::Native` is checked against its
//!   descriptor's `context` need before decoding: when `context` does not
//!   satisfy that need (`ExecutionContext::Struct::Satisfies`), `None` is
//!   returned so the caller keeps the existing Echo dispatcher with its own
//!   runtime. A satisfied row decodes through `Decode::Fn::Fn`; a decode error
//!   answers `Some(Err(error))` without dispatching.
//! - `Route::Legacy` and an unplanned capability return `None` before decoding
//!   or consulting the context, so the caller keeps the existing Echo
//!   dispatcher; `Route::Unavailable` and `Route::Degraded` return the same
//!   structured errors as `TryWithPlan`.
//! - An unknown wire returns `None`.
//!
//! ## Limits
//!
//! - The context is consulted only after a successful capability resolution and
//!   before decode. Context-free dispatch (`Dispatch::Try::Fn` and
//!   `Dispatch::TryWithPlan::Fn`) passes
//!   `ExecutionContext::Struct::Detached()`, so every row whose `context` need
//!   is `Runtime`, `ApplicationHandle` or `RuntimeAndHandle` returns `None`
//!   there; a production `MountainIPCInvoke` hook passes
//!   `ExecutionContext::Struct::Create(runtime, application_handle)`.

/// Attempts descriptor-backed dispatch for `Wire` under `Plan` and `Context`.
pub async fn Fn(
	Wire:&str,

	Arguments:&[Value],

	Plan:&Reactor::Capability::Plan,

	Context:&super::super::ExecutionContext::Struct,
) -> Option<Result<Value, String>> {

	let Descriptor = super::super::Descriptor::Find::Fn(Wire)?;

	match Plan.resolve(Descriptor.capability) {
		Some(Route::Native) => {
			if !Context.Satisfies(Descriptor.context) {
				return None;
			}

			match super::super::Decode::Fn::Fn(Wire, Arguments) {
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

use Reactor::Capability::Route;

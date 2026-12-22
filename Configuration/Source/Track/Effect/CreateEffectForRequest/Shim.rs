//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Shim: shim interceptor
//!
//! ## Contract
//!
//! - `DECLINING: bool`: `true`, declaring that `None` from `CreateEffect` means
//!   "not mine" so the dispatcher's `TryDeclining!` continues the chain.
//! - `Matches(&str) -> bool`: returns true whenever the shim gate is enabled.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: returns a null-ack effect when `SwallowMap::ShouldSwallow`
//!   matches, otherwise `None`.
//! - Refuses a method not in the swallow map by returning `None` (mechanism:
//!   `match`/`if` in `CreateEffect`; the `TryDeclining!` chain continues).
//!
//! ## Limits
//!
//! - Does not run any handler logic; a swallowed method always resolves to JSON
//!   `null`.
//! - Ignores `Parameters`.
//!
//! Cohesive mechanism: `DECLINING`, `Matches` and `CreateEffect` are the
//! shim domain contract read by the dispatcher macros.

use serde_json::Value;

use tauri::Runtime;

use crate::{
	Shim::{Gate, SwallowMap},
	Track::Effect::MappedEffectType::MappedEffect,
};

/// This domain may decline a method it claimed.
///
/// `None` from `CreateEffect` means "not mine", and the dispatcher's
/// `TryDeclining!` hands the method to the next domain. Every other domain is
/// dispatched with `Try!`, where `None` is the matched-without-handler error,
/// because a domain that claimed a method and then had no handler is a defect
/// rather than a decision. The declaration lives here as well as in the
/// dispatcher so a reader of this module knows which contract its `None`
/// follows; `Lower::Track` refuses a tree where the two disagree.
pub const DECLINING:bool = true;

/// Returns whether the shim gate is enabled.
///
/// True gives this module priority over every other domain module in the
/// dispatcher chain.
pub fn Matches(_method:&str) -> bool { Gate::Enabled::Fn() }

/// Returns a null-ack effect when `SwallowMap` swallows `method`, otherwise
/// `None` so the rest of the dispatcher chain can handle it.
pub fn CreateEffect<R:Runtime>(
	method:&str,

	_params:Value,
) -> Option<Result<MappedEffect, String>> {

	if SwallowMap::ShouldSwallow(method) {
		Some(Ok(Box::new(
			move |_run_time:std::sync::Arc<
				crate::RunTime::ApplicationRunTime::ApplicationRunTime,

			>|
			      -> std::pin::Pin<
				Box<
					dyn std::future::Future<Output = Result<Value, String>>
						+ Send,

				>,

			> {
				Box::pin(async move {
					Store::Discard::Ack(Store::Discard::Reason::New(
						"Shim:SwallowedMethod",
					))
				})
			},
		)))
	} else {
		None // let other domain modules handle it
	}
}

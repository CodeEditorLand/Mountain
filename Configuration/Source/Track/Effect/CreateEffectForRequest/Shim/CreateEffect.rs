//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Shim::CreateEffect: shim effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   returns a null-ack effect when `SwallowMap::ShouldSwallow` matches,
//!   otherwise `None`.
//! - Refuses a method not in the swallow map by returning `None` (mechanism:
//!   `match`/`if`; the `TryDeclining!` chain continues).
//!
//! ## Limits
//!
//! - Does not run any handler logic; a swallowed method always resolves to JSON
//!   `null`.
//! - Ignores `Parameters`.

/// Returns a null-ack effect when `SwallowMap` swallows `method`, otherwise
/// `None` so the rest of the dispatcher chain can handle it.
pub fn Fn<R:Runtime>(
	method:&str,

	_params:Value,
) -> Option<Result<MappedEffect, String>> {

	if SwallowMap::ShouldSwallow::Fn(method) {
		Some(Ok(Box::new(
			move |_run_time:std::sync::Arc<
				crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime,

			>|
			      -> std::pin::Pin<
				Box<
					dyn std::future::Future<Output = Result<Value, String>>
						+ Send,

				>,

			> {
				Box::pin(async move {
					Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Shim:SwallowedMethod",
						),
					)
				})
			},
		)))
	} else {
		None // let other domain modules handle it
	}
}

use serde_json::Value;

use tauri::Runtime;

use crate::{
	Shim::SwallowMap,
	Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
};

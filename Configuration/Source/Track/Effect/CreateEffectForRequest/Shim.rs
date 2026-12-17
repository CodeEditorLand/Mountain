//! # Mountain::Track::Effect::CreateEffectForRequest::Shim
//!
//! ## What this is
//!
//! Shim domain module getting first crack at every gRPC method before other
//! domains, gated behind `TierShim` (default `None`); when active and
//! `SwallowMap` matches it returns a null-ack effect, and it declares
//! `DECLINING = true` so `None` means "not mine" rather than a missing handler.
//!
//! ## What it refuses
//!
//! - Methods not in the swallow map: returns `None` and falls through the
//!   `Try!` chain.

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
/// follows; `Macro::Track` refuses a tree where the two disagree.
pub const DECLINING:bool = true;

/// Always true when the shim gate is active - gives this module
/// priority over every other domain module in the Try! chain.
pub fn Matches(_method:&str) -> bool { Gate::Enabled::Fn() }

/// If SwallowMap decides this method should be swallowed,
/// return a Null-ack effect. Otherwise return `None` so the
/// rest of the Try! chain can handle it.
pub fn CreateEffect<R:Runtime>(
	method:&str,

	_params:Value,
) -> Option<Result<MappedEffect, String>> {
	if SwallowMap::should_swallow(method) {
		let effect = move |_run_time:std::sync::Arc<
			crate::RunTime::ApplicationRunTime::ApplicationRunTime,
		>|
		      -> std::pin::Pin<
			Box<dyn std::future::Future<Output = Result<Value, String>> + Send>,
		> {
			Box::pin(async move { Ok(serde_json::json!(null)) })
		};

		Some(Ok(Box::new(effect)))
	} else {
		None // let other domain modules handle it
	}
}

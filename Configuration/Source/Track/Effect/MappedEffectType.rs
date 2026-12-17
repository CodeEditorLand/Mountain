//! # Mountain::Track::Effect::MappedEffectType
//!
//! ## What this is
//!
//! Type-erased unit of work for the dispatch layer: `MappedEffect` is a boxed
//! `FnOnce(Arc<ApplicationRunTime>) -> Pin<Box<dyn Future<Output =
//! Result<Value, String>> + Send>>` and `effect!` wraps an async body into that
//! boilerplate.
//!
//! ## What it refuses
//!
//! - Nothing at this level: all effects return `Result<Value, String>` for IPC
//!   compatibility.

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// A type alias for a boxed, runnable effect. This is the "type-erased" unit of
/// work that the dispatch logic can execute.
pub type MappedEffect = Box<
	dyn FnOnce(
			Arc<ApplicationRunTime>,
		)
			-> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>>
		+ Send,
>;

/// Wraps an async body into the full `MappedEffect` closure boilerplate.
/// `$run_time` names the `Arc<ApplicationRunTime>` parameter inside the body.
/// Before:
/// ```text
/// let effect = move |run_time: Arc<ApplicationRunTime>|
///     -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
///     Box::pin(async move { ... })
/// };
/// Some(Ok(Box::new(effect)))
/// ```
/// After: `effect!(run_time, { ... })`
#[macro_export]
macro_rules! effect {

	($run_time:ident, $body:block) => {{
		let effect = move |$run_time: std::sync::Arc<
			$crate::RunTime::ApplicationRunTime::ApplicationRunTime,

		>|
			-> std::pin::Pin<
			Box<
				dyn std::future::Future<Output = Result<serde_json::Value, String>>
					+ Send,

			>,

		> { Box::pin(async move $body) };

		Some(Ok(
			Box::new(effect) as $crate::Track::Effect::MappedEffectType::MappedEffect,
		))
	}};
}

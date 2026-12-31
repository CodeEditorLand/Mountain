//! # LibraryMountain::Track::Effect::MappedEffectType::Effect: the `effect!` macro
//!
//! ## Contract
//!
//! - `effect!(<run_time>, { <body> })`: wraps an async body into
//!   `Some(Ok(Box::new(effect) as MappedEffect))`, binding `$run_time` to the
//!   `Arc<ApplicationRunTime>`.
//! - `MUST` keep every effect's output `Result<Value, String>` for IPC
//!   compatibility.
//!
//! ## Limits
//!
//! - Does not catch panics or convert errors; each body chooses its own
//!   `Result`.
//! - Does not clone `run_time`; the closure consumes the `Arc`.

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
			$crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime,

		>|
			-> std::pin::Pin<
			Box<
				dyn std::future::Future<Output = Result<serde_json::Value, String>>
					+ Send,

			>,

		> { Box::pin(async move $body) };

		Some(Ok(
			Box::new(effect) as $crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect,
		))
	}};
}

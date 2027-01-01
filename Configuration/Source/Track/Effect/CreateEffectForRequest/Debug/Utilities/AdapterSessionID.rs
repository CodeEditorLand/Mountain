//! # CreateEffectForRequest::Debug::Utilities::AdapterSessionID: adapter handle resolver

/// Resolves an inline-adapter handle to the session id that owns it, falling
/// back to the raw handle text for an unknown adapter.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Runtime::Debug) fn Fn(
	RunTime: &crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime,

	Handle: &Value,
) -> String {
	let HandleText = super::KeyText::Fn(Handle);

	HandleText
		.parse::<u32>()
		.ok()
		.and_then(|Handle| {
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Debug
				.GetDebugSessionIDByAdapterHandle(Handle)
		})
		.unwrap_or(HandleText)
}

use serde_json::Value;

//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::LinkPresentation::LinkPresentationProviderHandleOf: provider handle lookup

/// Finds the registered link-presentation provider handle whose provider id
/// (or registry key) matches `ProviderId`.
pub(crate) fn Fn(
	State:&crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct,

	ProviderId:&str,
) -> Option<u32> {
	if ProviderId.is_empty() {
		return None;
	}

	if let Ok(Handle) = ProviderId.parse::<u32>() {
		if State.LinkPresentationProviders.Contains(&ProviderId.to_string()) {
			return Some(Handle);
		}
	}

	for Key in State.LinkPresentationProviders.Keys() {
		let Matches = State
			.LinkPresentationProviders
			.Get(&Key)
			.and_then(|Provider| {
				Provider
					.get("id")
					.and_then(Value::as_str)
					.map(|ID| ID == ProviderId)
			})
			.unwrap_or(false);

		if Matches {
			if let Ok(Handle) = Key.parse::<u32>() {
				return Some(Handle);
			}
		}
	}

	None
}

use serde_json::Value;

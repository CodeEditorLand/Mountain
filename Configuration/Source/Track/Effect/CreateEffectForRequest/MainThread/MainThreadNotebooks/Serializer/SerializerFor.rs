//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer::SerializerFor: serializer resolver

/// Resolves the registered serializer handle for `ViewType`/`URI`.
pub(in super::super) fn Fn(
	State: &NotebookState,

	ViewType: &str,

	URI: &str,
) -> Option<(String, String)> {
	let Path = URI.split('?').next().unwrap_or(URI);

	let mut Fallback: Option<(String, String)> = None;

	for Key in State.Serializers.Keys() {
		let Some(Entry) = State.Serializers.Get(&Key) else {
			continue;
		};

		let EntryViewType = Entry
			.get("viewType")
			.or_else(|| Entry.get("notebookType"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if !ViewType.is_empty()
			&& !EntryViewType.is_empty()
			&& EntryViewType != ViewType
		{
			continue;
		}

		if !ViewType.is_empty() && EntryViewType == ViewType {
			return Some((Key, EntryViewType));
		}

		if let Some(Registration) = Entry.get("registration") {
			if Registration
				.get("filenamePattern")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
				.iter()
				.any(|Pattern| {
					super::PatternMatches::Fn(Pattern, Path)
						|| super::PatternMatches::Fn(Pattern, URI)
				}) {
				return Some((Key, EntryViewType));
			}
		}

		if Fallback.is_none() {
			Fallback = Some((Key, EntryViewType));
		}
	}

	if ViewType.is_empty() { Fallback } else { None }
}

use serde_json::Value;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::FeaturesNotebookState as NotebookState;

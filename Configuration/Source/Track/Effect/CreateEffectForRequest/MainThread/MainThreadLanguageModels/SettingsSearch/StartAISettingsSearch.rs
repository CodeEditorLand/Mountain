//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::StartAISettingsSearch: AI settings-search fan-out

/// Starts one AI settings search across every registered settings-search
/// provider by sending
/// `ExtHostAiSettingsSearch$startSearch(handle, query, option, token)`.
///
/// Providers stream results back through the `handleSearchResult` effect into
/// `SettingsSearchResults`; a provider whose reverse call fails is skipped and
/// absent from the returned handle list. State machine: ProviderRegistered ->
/// SearchStarted -> ResultsStreamed. When `SearchID` is supplied, a
/// `startAISettingsSearch` cancellation dispatch naming the same id stops the
/// fan-out before the next provider is called and wakes the watch signal of
/// the in-flight `$startSearch` request so Vine sends `CancelOperation`.
///
/// `ReactorProviders` classification: under the feature both the cancellable
/// and non-cancellable `$startSearch` branches route through
/// `ReactorProviders::Protocols::Settings_Search_Request` (the shared protocol
/// proactor with the same 15 s transport timeout, the same watch signal for
/// cancellation and the same `"<wire>: <error>"` error text); a provider whose
/// proactor outcome is not `Delivered` is skipped exactly like a failed direct
/// send. With the feature off the original `ReverseRequestCancellable` /
/// `Utilities::ReverseRequest` calls are unchanged.
pub async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Query:String,

	Option:Value,

	SearchID:Option<String>,
) -> Vec<Value> {

	let State = &run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.LanguageModels;

	let mut Started:Vec<Value> = Vec::new();

	for Key in State.SettingsSearchProviders.Keys() {
		if let Some(ID) = SearchID.as_deref() {
			if super::Cancellation::IsSettingsSearchCancelled::Fn(ID) {
				dev_log!(
					"mainthread",

					"[MainThreadLanguageModels] AI settings search {} cancelled before provider {}",

					ID,

					Key
				);

				break;
			}
		}

		let Parameters =
			json!([HandleValue(&Key), Query.clone(), Option.clone()]);

		#[cfg(feature = "ReactorProviders")]
		let Outcome = {
			let CancelSignal = SearchID
				.as_deref()
				.map(super::Cancellation::SettingsSearchSignal::Fn);

			crate::Environment::Language::ReactorProviders::Protocols::Settings_Search_Request(
				&run_time.Environment,

				"ExtHostAiSettingsSearch$startSearch",

				Parameters,

				15000,

				CancelSignal,
			)
			.await
		};

		#[cfg(not(feature = "ReactorProviders"))]
		let Outcome = if let Some(ID) = SearchID.as_deref() {
			super::ReverseRequestCancellable::Fn(
				run_time,

				"ExtHostAiSettingsSearch$startSearch",

				Parameters,

				15000,

				super::Cancellation::SettingsSearchSignal::Fn(ID),
			)
			.await
		} else {
			ReverseRequest(
				run_time,

				"ExtHostAiSettingsSearch$startSearch",

				Parameters,

				15000,
			)
			.await
		};

		if Outcome.is_err() {
			if let Some(ID) = SearchID.as_deref() {
				if super::Cancellation::IsSettingsSearchCancelled::Fn(ID) {
					break;
				}
			}

			continue;
		}

		Started.push(HandleValue(&Key));
	}

	if let Some(ID) = SearchID.as_deref() {
		super::Cancellation::ForgetSettingsSearchCancellation::Fn(ID);
	}

	Started
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::MainThread::Utilities::HandleValue::Fn as HandleValue,
	dev_log,
};

#[cfg(not(feature = "ReactorProviders"))]
use crate::Track::Effect::CreateEffectForRequest::MainThread::Utilities::ReverseRequest::Fn as ReverseRequest;

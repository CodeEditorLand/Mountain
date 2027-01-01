//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::CreateEffect: AI settings search effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for the one live `MainThread` family method,
//!   `startAISettingsSearch`, and returns `None` for every other method.
//! - `startAISettingsSearch` reads `{ searchID, cancel, query, option }` or
//!   positional `(query, option)` arguments. `{ cancel: true, searchID }` marks
//!   that search cancelled through `SettingsSearch::Cancellation`; an empty
//!   query or an empty `SettingsSearchProviders` registry returns the typed
//!   error. A live search runs `SettingsSearch::StartAISettingsSearch::Fn` and
//!   emits `sky://aiSettingsSearch/started` with `{ providers, query, searchID
//!   }`.
//! - `MUST` keep real state in
//!   `ApplicationState.Feature.MainThread.LanguageModels`: providers, tools,
//!   embedding/AI provider registrations, chat requests, streamed response
//!   parts, tool invocations and settings-search results. The state helpers
//!   under `Models/`, `SettingsSearch/`, `Values/` and the
//!   `NotifyAuthenticationAccessChanged`/`Refresh*` senders stay live for the
//!   environment providers and other effect domains.
//! - Every other language-model family arm was refused by the generated
//!   MainThread ownership gate (`MountainForward=false`, stock renderer owns
//!   the wire method) and was deleted together with its `Matches` entries and
//!   EffectClaims rows.
//!
//! ## Limits
//!
//! - Only `startAISettingsSearch` is constructed here; the stock renderer owns
//!   every other language-model wire method.
//! - Emit failures are logged at warn level and never fail the effect.

/// Builds the language-model effect for `MethodName`, or `None` when not
/// matched.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"startAISettingsSearch" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let SearchID = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("searchID")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				// Cancellation: Sky reuses the existing
				// `startAISettingsSearch` effect with `{ cancel: true, searchID
				// }` so no new Track claim is needed. The marker is consulted
				// by `StartAISettingsSearch` before each provider call.
				let CancelRequested = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("cancel")
							.and_then(Value::as_bool)
							.unwrap_or(false)
					},

					_ => false,
				};

				if CancelRequested {
					super::SettingsSearch::Cancellation::CancelSettingsSearch::Fn(&SearchID);

					return Ok(json!({
						"cancelled": true,
						"searchID": SearchID,
					}));
				}

				let Query = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("query")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => KeyAt(&Parameters, 0),
				};

				if Query.is_empty() {
					return Err("startAISettingsSearch failed: missing query"
						.to_string());
				}

				if State.SettingsSearchProviders.Keys().is_empty() {
					return Err(
						"startAISettingsSearch failed: No settings search \
						 providers registered"
							.to_string(),
					);
				}

				let Option = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("option")
							.or_else(|| Object.get("options"))
							.cloned()
					},

					_ => Parameters.get(1).cloned(),
				}
				.filter(|Value_| !Value_.is_null())
				.unwrap_or_else(
					|| json!({ "embeddingsOnly": false, "limit": 5 }),
				);

				let Started = super::SettingsSearch::StartAISettingsSearch::Fn(
					&run_time,
					Query.clone(),
					Option,
					if SearchID.is_empty() {
						None
					} else {
						Some(SearchID.clone())
					},
				)
				.await;

				if let Err(Error) =
					run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://aiSettingsSearch/started",
						json!({
							"providers": Started.clone(),
							"query": Query.clone(),
							"searchID": SearchID.clone(),
						}),
					) {
					crate::dev_log!(
						"ipc",
						"warn: [SkyEmit] targeted renderer emit failed: {:?}",
						Error
					);
				}

				Ok(json!({
					"providers": Started,
					"query": Query,
					"searchID": SearchID,
				}))
			})
		},

		_ => None,
	}
}

use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::Track::Effect::{
	CreateEffectForRequest::MainThread::Utilities::KeyAt::Fn as KeyAt,
	MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
};

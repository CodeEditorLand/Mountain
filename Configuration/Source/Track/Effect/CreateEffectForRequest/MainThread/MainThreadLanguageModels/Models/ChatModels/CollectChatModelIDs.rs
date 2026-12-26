//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::CollectChatModelIDs: chat model identifier collection

/// Collects the current ext-host chat model identifiers across every
/// registered vendor (`ExtHostChatProvider$provideLanguageModelChatInfo`).
pub(in super::super::super) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,
) -> Vec<String> {

	let State = &run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.LanguageModels;

	let Vendors:Vec<String> = State.Providers.Keys();

	let mut IDs:Vec<String> = Vec::new();

	for VendorKey in Vendors {
		let VendorName = State
			.Providers
			.Get(&VendorKey)
			.and_then(|Entry| {
				Entry.get("vendor").and_then(Value::as_str).map(str::to_string)
			})
			.unwrap_or_else(|| VendorKey.clone());

		let Ok(Answer) = ReverseRequest(
			run_time,

			"ExtHostChatProvider$provideLanguageModelChatInfo",

			json!([VendorName, { "silent": true }]),

			15000,
		)
		.await
		else {
			continue;
		};

		let Some(Models) = Answer.as_array() else {
			continue;
		};

		for Model in Models {
			if let Some(Identifier) =
				Model.get("identifier").and_then(Value::as_str)

			{
				IDs.push(Identifier.to_string());
			}
		}
	}

	IDs.sort();

	IDs.dedup();

	IDs
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

use crate::Track::Effect::CreateEffectForRequest::MainThread::Utilities::ReverseRequest::Fn as ReverseRequest;

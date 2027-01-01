//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged: model access-list push after an internal auth-session change

/// Re-evaluates the ext-host model access list after an internal
/// authentication session (`__<provider-extension>/...`) changes.
///
/// Called by the authentication provider when a session is stored or removed;
/// sends `ExtHostChatProvider$updateModelAccesslist` with `enabled: true/false`
/// for every extension that selected chat models so revocations reach the
/// ext host even without a new `selectChatModels` call.
pub async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	AuthProviderID: &str,
) {
	let Some(ProviderExtension) = AuthProviderID
		.strip_prefix("__")
		.and_then(|Rest| Rest.split('/').next())
		.filter(|Text| !Text.is_empty())
	else {
		return;
	};

	let State = &Environment.ApplicationState.Feature.MainThread.LanguageModels;

	let Prefix = format!("__{}/", ProviderExtension);

	let Enabled = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.AuthenticationSessions
		.Keys()
		.into_iter()
		.any(|Key| Key.starts_with(&Prefix));

	let mut Requesters: Vec<String> = State
		.SelectedModels
		.Get("accessRequesters")
		.and_then(|Value_| Value_.as_array().cloned())
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	// Fallback for a selection made through the trait path (which does not
	// record `accessRequesters`): the last stored selector names its requester.
	if Requesters.is_empty() {
		if let Some(Requester) = State
			.SelectedModels
			.Get("selector")
			.and_then(|Record| {
				Record
					.get("selector")
					.and_then(|Selector| Selector.get("extension"))
					.map(KeyText)
			})
			.filter(|Text| !Text.is_empty())
		{
			Requesters.push(Requester);
		}
	}

	let mut Entries: Vec<Value> = Vec::new();

	for Requester in Requesters {
		if Requester == ProviderExtension {
			continue;
		}

		Entries.push(json!({
			"enabled": Enabled,
			"from": super::Models::ChatModels::IdentifierRecord::Fn(&Requester),
			"to": super::Models::ChatModels::IdentifierRecord::Fn(ProviderExtension),
		}));
	}

	super::Models::ChatModels::NotifyModelAccessChanged::Fn(Entries).await;
}

use serde_json::{Value, json};

use crate::Track::Effect::CreateEffectForRequest::MainThread::Utilities::KeyText::Fn as KeyText;

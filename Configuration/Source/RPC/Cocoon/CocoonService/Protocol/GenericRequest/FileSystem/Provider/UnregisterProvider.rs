//! # GenericRequest::FileSystem::Provider::UnregisterProvider: remove an extension file-system provider
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   removes the registration identified by `handle` (object field or
//!   positional `0`), or by `scheme` (object field, positional `1`, or
//!   positional `0` when no handle is present), from
//!   `Environment::FileSystemProvider::Registry` and replies `{ "removed":
//!   <bool>, "success": true }`.
//! - `MUST` accept `$unregisterProvider(handle)`'s positional array and named
//!   object shapes (mechanism: `Registry::Parameters::NumberAt::Fn` +
//!   `Parameters::Text::Fn`).
//! - An absent handle/scheme is a no-op answered with `"removed": false`; a
//!   removal of an unknown entry is not an error (mechanism: `match` on
//!   `Option`).
//! - `MUST` remove the registry entry before replying so later
//!   `fs.*`/`FileSystem.*` calls on the scheme return the unsupported-scheme
//!   error instead of calling a disposed provider.
//! - When a numeric `handle` is present, `MUST` also prune that handle from the
//!   MainThread provider registries that share the bare `unregisterProvider`
//!   wire name: speech/voice-live/automation providers, language-model
//!   proxy/ignored-file/embedding/related-information/settings-search
//!   providers, and chat prompt-file/participant-detection/customization/
//!   session-controller/session-content/agent-completion/context/debug-log
//!   providers (and the context items of a removed context provider). It also
//!   prunes the MainThread search-provider registries through
//!   `Environment::SearchProvider::Helpers::PruneSearchProviders::Fn`:
//!   file/text search rows whose entry carries the handle (or whose key is the
//!   payload scheme) and the AI text-search row keyed by the handle string.
//! - After pruning `EmbeddingProviders`, `MUST` schedule the detached
//!   embedding model-set refresh through
//!   `Environment::Language::EmbeddingProviderRefresh::Schedule::Fn`, which
//!   spawns
//!   `MainThread::Families::MainThreadLanguageModels::RefreshEmbeddingModelSetForEnvironment::Fn`
//!   on the current Tokio runtime when one is available, so the ext host
//!   receives `ExtHostEmbeddings$acceptEmbeddingModels` when the remaining
//!   model-id set changed (mechanism: `tokio::runtime::Handle::try_current` +
//!   `Handle::spawn`).
//!
//! ## Limits
//!
//! - A handle that names a different provider than expected is still removed;
//!   the payload carries no scheme to cross-check.
//! - The bare `unregisterProvider` wire name is shared by several MainThread
//!   shapes (file system, search, speech, language models, chat artifacts). The
//!   ext-host handle pools are per-proxy, so a bare unregistration from another
//!   shape whose numeric handle collides with a registered file-system handle
//!   would remove that file-system entry. Relay should shape-qualify
//!   `MainThreadFileSystemShape/$unregisterProvider` to
//!   `unregisterFileSystemProvider` to eliminate the ambiguity; this handler
//!   cannot distinguish the callers from the payload alone.
//! - The reply carries no provider details beyond `removed`; pruning is keyed
//!   by the string form of the handle and does not report how many sibling
//!   registrations were removed.
//! - The embedding refresh is detached and fire-and-forget: outside a Tokio
//!   runtime it is not scheduled (the prune still applies), and a failed
//!   `$acceptEmbeddingModels` notification is logged, not reported in the
//!   reply.

/// Removes the provider registration and acknowledges it.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Handle = Registry::Parameters::NumberAt::Fn(&Params, "handle", 0);

	let Scheme = {
		let Primary =
			super::super::super::Parameters::Text::Fn(&Params, "scheme", 1);

		match Primary.is_empty() {
			true => {
				super::super::super::Parameters::Text::Fn(&Params, "scheme", 0)
			},

			false => Primary,
		}
	};

	// The bare `unregisterProvider` wire name is shared by the file-system,
	// speech, language-model and chat-artifact shapes; prune the handle from
	// those sibling provider registries too so disposed providers stop being
	// visible to their getters.
	if let Some(Handle) = Handle {
		let HandleText = Handle.to_string();

		let Services =
			&Environment.ApplicationState.Feature.MainThread.Services;

		crate::MainThreadWriteSync!(
			Services.SpeechProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Services.VoiceLiveProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Services.AutomationProviders,

			Remove(&HandleText)
		);

		let Models =
			&Environment.ApplicationState.Feature.MainThread.LanguageModels;

		crate::MainThreadWriteSync!(Models.ProxyProviders, Remove(&HandleText));

		crate::MainThreadWriteSync!(
			Models.FileIgnoreProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Models.EmbeddingProviders,

			Remove(&HandleText)
		);

		// The prune above is synchronous while the model-set refresh is async;
		// schedule the same refresh the dedicated `unregisterEmbeddingProvider`
		// effect awaits so the ext host learns about the removed model set
		// through `$acceptEmbeddingModels`.
		crate::Environment::Language::EmbeddingProviderRefresh::Schedule::Fn(
			Environment,

			&HandleText,
		);

		crate::MainThreadWriteSync!(
			Models.RelatedInformationProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Models.SettingsSearchProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Models.AIEmbeddingVectorProviders,

			Remove(&HandleText)
		);

		let Chat = &Environment.ApplicationState.Feature.MainThread.Chat;

		crate::MainThreadWriteSync!(
			Chat.PromptFileProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Chat.ParticipantDetectionProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Chat.SessionCustomizationProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Chat.SessionItemControllers,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Chat.SessionContentProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(
			Chat.AgentCompletionsProviders,

			Remove(&HandleText)
		);

		crate::MainThreadWriteSync!(Chat.ContextProviders, Remove(&HandleText));

		crate::MainThreadWriteSync!(Chat.ContextItems, Remove(&HandleText));

		crate::MainThreadWriteSync!(
			Chat.DebugLogProviders,

			Remove(&HandleText)
		);

		// Release the typed broker keys this handle may own in the chat family.
		for Scope in [
			"promptFile",

			"participantDetection",

			"sessionCustomization",

			"sessionItemController",

			"sessionContent",

			"context",

			"debugLog",
		] {
			let _ = Chat
				.Registrations
				.Release_Chat(&format!("{}:{}", Scope, HandleText));
		}

		// Search providers are keyed by scheme (file/text, handle in the
		// entry) or by handle (AI text search); prune the matching rows so a
		// disposed extension search provider stops being invoked.
		crate::Environment::SearchProvider::Helpers::PruneSearchProviders::Fn(
			Environment,

			Handle,

			&Scheme,
		);
	}

	match match Handle {
		Some(Handle) => {
			Registry::Lookup::UnregisterByHandle::Fn(Handle).or_else(|| {
				match Scheme.trim().is_empty() {
					true => None,

					false => Registry::Lookup::UnregisterByScheme::Fn(&Scheme),
				}
			})
		},

		None => {
			match Scheme.trim().is_empty() {
				true => None,

				false => Registry::Lookup::UnregisterByScheme::Fn(&Scheme),
			}
		},
	} {
		Some(Registration) => {
			super::super::Ok::Fn(
				RequestID,

				&json!({
					"handle": Registration.Handle,
					"removed": true,
					"scheme": Registration.Scheme,
					"success": true,
				}),
			)
		},

		None => {
			super::super::Ok::Fn(
				RequestID,

				&json!({
					"removed": false,
					"success": true,
				}),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::{
	FileSystemProvider::Registry,
	MountainEnvironment::MountainEnvironment,
};

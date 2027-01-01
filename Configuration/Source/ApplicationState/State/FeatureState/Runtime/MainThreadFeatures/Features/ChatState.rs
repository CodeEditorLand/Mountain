//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState: ChatState

/// Chat registries: agents, session controllers, context providers and debug
/// plumbing.
pub struct FeaturesChatState {
	/// Agent handle -> `{ handle, extensionId, id, metadata }`.
	pub Agents: Registry,

	/// Agent handle -> completions provider registration.
	pub AgentCompletionsProviders: Registry,

	/// Detection-provider handle -> registration.
	pub ParticipantDetectionProviders: Registry,

	/// Session-customization handle -> registration.
	pub SessionCustomizationProviders: Registry,

	/// Prompt-file provider handle -> registration.
	pub PromptFileProviders: Registry,

	/// Session item controller handle -> `{ handle, chatSessionType, ... }`.
	pub SessionItemControllers: Registry,

	/// Session content provider handle -> `{ handle, scheme }`.
	pub SessionContentProviders: Registry,

	/// Context provider handle -> registration.
	pub ContextProviders: Registry,

	/// Context provider handle -> resolved workspace context items.
	pub ContextItems: Registry,

	/// Debug log provider handle -> registration.
	pub DebugLogProviders: Registry,

	/// Chat request id -> array of debug events.
	pub DebugEvents: Registry,

	/// Output renderer view type -> registration.
	pub OutputRenderers: Registry,

	/// Status entry id -> `{ id, state }`.
	pub StatusEntries: Registry,

	/// Quota id -> quota payload.
	pub Quotas: Registry,

	/// Session resource key -> session item.
	pub Sessions: Registry,

	/// Session resource key -> input state groups.
	pub SessionInputStates: Registry,

	/// Customization provider handle -> change counter.
	pub Customizations: Registry,

	/// Prompt-file provider handle -> change counter.
	pub PromptFiles: Registry,

	/// Notification handle -> `{ handle, payload }`.
	pub Notifications: Registry,

	/// Core-debug subscription flag (`"active"` -> boolean).
	pub CoreDebugSubscriptions: Registry,

	/// Active chat session transfer target (`"workspace"` -> payload).
	pub ActiveChatSession: Registry,

	/// Custom chat agent URI -> custom agent DTO.
	pub CustomAgents: Registry,

	/// Instruction file URI -> instruction DTO.
	pub Instructions: Registry,

	/// Skill file URI -> skill DTO.
	pub Skills: Registry,

	/// Slash-command URI -> slash-command DTO.
	pub SlashCommands: Registry,

	/// Hook configuration URI -> hook DTO.
	pub Hooks: Registry,

	/// Agent plugin URI -> plugin DTO.
	pub Plugins: Registry,

	/// Chat session item key -> session item snapshot.
	pub SessionItems: Registry,

	/// Typed provider-registration broker: one owner per chat provider key.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod ImplDefault;

/// Chat-state reactor tests (only compiled under `ReactorMainThread`).
#[cfg(feature = "ReactorMainThread")]
pub mod Reactor;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `ChatState::default()` must be valid outside a Tokio runtime: every
	// registry handle starts with an empty snapshot (and every counter
	// handle at 1), spawning nothing until an async write.
	let State = ChatState::default();

	assert!(State.Agents.IsEmpty());

	assert!(State.AgentCompletionsProviders.IsEmpty());

	assert!(State.ParticipantDetectionProviders.IsEmpty());

	assert!(State.SessionCustomizationProviders.IsEmpty());

	assert!(State.PromptFileProviders.IsEmpty());

	assert!(State.SessionItemControllers.IsEmpty());

	assert!(State.SessionContentProviders.IsEmpty());

	assert!(State.ContextProviders.IsEmpty());

	assert!(State.ContextItems.IsEmpty());

	assert!(State.DebugLogProviders.IsEmpty());

	assert!(State.DebugEvents.IsEmpty());

	assert!(State.OutputRenderers.IsEmpty());

	assert!(State.StatusEntries.IsEmpty());

	assert!(State.Quotas.IsEmpty());

	assert!(State.Sessions.IsEmpty());

	assert!(State.SessionInputStates.IsEmpty());

	assert!(State.Customizations.IsEmpty());

	assert!(State.PromptFiles.IsEmpty());

	assert!(State.Notifications.IsEmpty());

	assert!(State.CoreDebugSubscriptions.IsEmpty());

	assert!(State.ActiveChatSession.IsEmpty());

	assert!(State.CustomAgents.IsEmpty());

	assert!(State.Instructions.IsEmpty());

	assert!(State.Skills.IsEmpty());

	assert!(State.SlashCommands.IsEmpty());

	assert!(State.Hooks.IsEmpty());

	assert!(State.Plugins.IsEmpty());

	assert!(State.SessionItems.IsEmpty());

	let Aggregate = MainThreadState::default();

	assert!(Aggregate.Chat.Agents.IsEmpty());

	assert!(Aggregate.Chat.SessionItems.IsEmpty());
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::State::CoreStateRow as MainThreadState,
	Features::ChatState::FeaturesChatState as ChatState,
};

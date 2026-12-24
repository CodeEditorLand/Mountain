//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::PromptFiles::PromptFileRegistry: prompt-file registry lookup

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::Registry::Struct as Registry,
	Features::ChatState::Struct as ChatState,
};

/// Returns the `Chat.*` registry that stores one prompt-file type's resources.
pub(in super::super) fn Fn<'A>(
	State:&'A ChatState,

	Type:&str,
) -> Option<&'A Registry> {
	match Type {
		"agent" => Some(&State.CustomAgents),

		"instructions" => Some(&State.Instructions),

		"skill" => Some(&State.Skills),

		"hook" => Some(&State.Hooks),

		_ => None,
	}
}

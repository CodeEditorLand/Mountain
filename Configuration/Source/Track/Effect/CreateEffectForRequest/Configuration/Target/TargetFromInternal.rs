//! # CreateEffectForRequest::Configuration::Target::TargetFromInternal: extHost target mapping

use Common::Configuration::DTO::Target;

/// Maps the extHost internal `ConfigurationTarget` number to Common's target.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(Value:Option<u64>) -> Target::Enum {
	match Value {
		// `APPLICATION` and `USER` both write to the user settings store.
		Some(1) | Some(2) => Target::Enum::User,

		Some(3) => Target::Enum::UserLocal,

		// Land has no settings-sync backend, so remote user settings share
		// the user store.
		Some(4) => Target::Enum::User,

		Some(5) => Target::Enum::Workspace,

		Some(6) => Target::Enum::WorkspaceFolder,

		Some(7) => Target::Enum::Default,

		Some(8) => Target::Enum::Memory,

		_ => Target::Enum::User,
	}
}

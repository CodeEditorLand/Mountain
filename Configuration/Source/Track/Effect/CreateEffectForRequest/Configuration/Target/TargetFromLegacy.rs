//! # CreateEffectForRequest::Configuration::Target::TargetFromLegacy: legacy target mapping

use Common::Configuration::DTO::Target;

/// Maps the legacy Sky/Wind target number (`0`/`1`/`2`) to Common's target.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(Value:Option<u64>) -> Target::Enum {
	match Value {
		Some(1) => Target::Enum::Workspace,

		Some(2) => Target::Enum::WorkspaceFolder,

		_ => Target::Enum::User,
	}
}

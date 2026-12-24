//! # CreateEffectForRequest::Configuration::Target::LegacyTargetOf: legacy target value mapping

use Common::Configuration::DTO::Target;
use serde_json::Value;

use super::TargetFromLegacy::Fn as TargetFromLegacy;

/// Maps a legacy target value that may be a number or a variant name.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(Value:Option<&Value>) -> Target::Enum {
	match Value {
		Some(Raw) if Raw.is_number() => TargetFromLegacy(Raw.as_u64()),

		Some(Raw) if Raw.is_string() => {
			match Raw.as_str().unwrap_or("") {
				"Workspace" | "workspace" => Target::Enum::Workspace,

				"WorkspaceFolder" | "workspaceFolder" | "workspacefolder" => {
					Target::Enum::WorkspaceFolder
				},

				"Memory" | "memory" => Target::Enum::Memory,

				"UserLocal" | "userLocal" => Target::Enum::UserLocal,

				_ => Target::Enum::User,
			}
		},

		_ => Target::Enum::User,
	}
}

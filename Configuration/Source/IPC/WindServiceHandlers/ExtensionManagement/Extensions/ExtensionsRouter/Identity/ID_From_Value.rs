//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Identity::ID_From_Value::Fn: ID_From_Value

/// The extension identifier one value names: a string, its `id` field, its
/// `identifier.id` envelope or an `extension` wrapper around any of those.
pub(crate) fn Fn(Value:&Value) -> Option<String> {

	match Value {
		Value::String(ID) => Some(ID.clone()),

		Other => {
			if let Some(ID) = Other.get("id").and_then(Value::as_str) {
				return Some(ID.to_string());
			}

			if let Some(ID) = Other
				.get("identifier")
				.and_then(|Identifier| Identifier.get("id"))
				.and_then(Value::as_str)

			{
				return Some(ID.to_string());
			}

			Other.get("extension").and_then(Fn)
		},
	}
}

use std::sync::Arc;

use Common::ExtensionManagement::ContractExtensionManagement as _;

use serde_json::{Value, json};

use crate::{
	ApplicationState::State::FeatureState::ExtensionMetadata,
	IPC::WindServiceHandlers::{
		ExtensionManagement::{
			Extension::{
				ExtensionGetManifest,
				ExtensionInstall,
				ExtensionUninstall,
			},
			Extensions::{
				ExtensionsGet::Fn as ExtensionsGet,
				ExtensionsGetAll::Fn as ExtensionsGetAll,
				ExtensionsGetInstalled::Dispatch::Fn::Fn as ExtensionsGetInstalled,
				ExtensionsIsActive::Fn as ExtensionsIsActive,
			},
		},
		Shared::Utilities::{
			Path::PathExtraction,
			Wire::JSONValueHelpers::ArgString::Fn as ArgString,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

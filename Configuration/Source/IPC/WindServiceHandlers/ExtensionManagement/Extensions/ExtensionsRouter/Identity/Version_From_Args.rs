//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Identity::Version_From_Args::Fn: Version_From_Args

/// The version one download argument names: a bare string in the second slot
/// or the `version` field of an extension envelope.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) fn Fn(
	Arguments:&[Value],
) -> String {

	match Arguments.get(1) {
		Some(Value::String(Version)) => Version.clone(),

		_ => {
			Arguments
				.first()
				.and_then(|Each| Each.get("version"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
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

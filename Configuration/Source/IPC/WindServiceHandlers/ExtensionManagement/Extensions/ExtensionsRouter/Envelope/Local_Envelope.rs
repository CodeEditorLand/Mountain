//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Envelope::Local_Envelope::Fn: Local_Envelope

/// Builds an `ILocalExtension`-shaped envelope for one extension directory
/// copied by `installExtensionsFromProfile`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) fn Fn(
	ID:&str,

	Directory:&std::path::Path,

	mut Manifest:Value,
) -> Value {

	let Location = crate::VSCode::base::common::uri::URI::revive::Fn(Some(
		&Value::String(crate::VSCode::base::common::uri::URI::file::URL::Fn(
			Directory,
		)),
	));

	if let Value::Object(ref mut Fields) = Manifest {
		// `ILocalExtension.manifest` is an `IExtensionManifest` and must not
		// carry `extensionLocation`; the envelope's `location` below is the
		// tagged URI the renderer revives. A string copy in the manifest would
		// override that URI in VS Code's `toExtensionDescription`
		// (`...extension.manifest` spread) and make
		// `getExtensionManagementServer` throw `Invalid Extension file:///...`.
		Fields.remove("extensionLocation");
	}

	json!({
		"forceAutoUpdate": false,
		"hasPreReleaseVersion": false,
		"identifier": { "id": ID },
		"isApplicationScoped": false,
		"isBuiltin": false,
		"isMachineScoped": false,
		"isPreReleaseVersion": false,
		"isValid": true,
		"isWorkspaceScoped": false,
		"location": Location,
		"manifest": Manifest,
		"pinned": false,
		"preRelease": false,
		"private": false,
		"publisherId": Value::Null,
		"size": 0,
		"source": "vsix",
		"targetPlatform": "undefined",
		"type": 1,
		"updated": false,
		"validations": [],
	})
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

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn manifest_never_carries_a_string_extension_location() {
		let Result = Fn(
			"dbaeumer.vscode-eslint",

			std::path::Path::new(
				"C:/Users/user/.fiddee/extensions/dbaeumer.vscode-eslint-3.0.34",
			),

			json!({
				"extensionLocation": "file:///C:/Users/user/.fiddee/extensions/dbaeumer.vscode-eslint-3.0.34",
				"name": "vscode-eslint",
				"publisher": "dbaeumer",
				"version": "3.0.34"
			}),
		);

		assert!(
			Result["manifest"].get("extensionLocation").is_none(),

			"ILocalExtension.manifest must stay an IExtensionManifest"
		);

		assert_eq!(Result["manifest"]["name"], json!("vscode-eslint"));

		assert_eq!(Result["location"]["$mid"], json!(1));

		assert_eq!(Result["location"]["scheme"], json!("file"));
	}
}

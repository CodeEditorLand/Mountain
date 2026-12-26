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
		Fields.insert("extensionLocation".to_string(), Location.clone());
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

use Common::ExtensionManagement::Trait as _;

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
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Envelope::Install_From_Gallery::Fn: Install_From_Gallery
//!

/// Download one gallery extension's VSIX and install it through the local
/// VSIX path; answers the `ILocalExtension` envelope `ExtensionInstall`
/// returns.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) async fn Fn(
	Extension:&Value,

	ApplicationHandle:&tauri::AppHandle,

	RunTime:&Arc<ApplicationRunTime>,
) -> Result<Value, String> {
	let Identifier = super::super::Identity::Id_From_Value::Fn(Extension).ok_or_else(|| {
		String::from(
			"extensions:installFromGallery requires an extension identifier",
		)
	})?;

	dev_log!(
		"extensions",
		"extensions:installFromGallery downloading and installing {}",
		Identifier
	);

	// `ExtensionInstall` owns the gallery-identifier branch (including
	// `properties.targetPlatform` selection), so hand it the original
	// `IGalleryExtension` envelope rather than a pre-downloaded URI.
	ExtensionInstall::Fn::Fn(
		ApplicationHandle.clone(),
		RunTime.clone(),
		vec![Extension.clone()],
	)
	.await
}

use std::sync::Arc;

use Common::ExtensionManagement::Trait as _;

use serde_json::{Value, json};


use crate::{
	ApplicationState::State::FeatureState::ExtensionMetadata,
	IPC::WindServiceHandlers::{
		ExtensionManagement::Extension::{
			ExtensionGetManifest,
			ExtensionInstall,
			ExtensionUninstall,
		},
		ExtensionManagement::Extensions::{
			ExtensionsGet::Fn as ExtensionsGet,
			ExtensionsGetAll::Fn as ExtensionsGetAll,
			ExtensionsGetInstalled::Dispatch::Fn::Fn as ExtensionsGetInstalled,
			ExtensionsIsActive::Fn as ExtensionsIsActive,
		},
		Shared::Utilities::{
	Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	Path::PathExtraction,
},
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

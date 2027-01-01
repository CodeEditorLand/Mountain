//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Envelope::Install_From_Gallery::Fn: Install_From_Gallery

/// Download one gallery extension's VSIX and install it through the local
/// VSIX path; answers the `ILocalExtension` envelope `ExtensionInstall`
/// returns.
///
/// `Options` is the workbench's `InstallOptions` object (for
/// `extensions:installFromGallery`) or the `options` field of one
/// `extensions:installGalleryExtensions` item: it is forwarded as `Args[1]`
/// so `ExtensionInstall::Commit_Install` can persist its metadata and echo
/// its `profileLocation`/`operation` in the completed-install event. A
/// non-object value is omitted.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) async fn Fn(
	Extension:&Value,

	Options:&Value,

	ApplicationHandle:&tauri::AppHandle,

	RunTime:&Arc<ApplicationRunTime>,
) -> Result<Value, String> {

	dev_log!(
		"extensions",

		"extensions:installFromGallery downloading and installing {}",

		super::super::Identity::ID_From_Value::Fn(Extension).ok_or_else(
			|| {
				String::from(
					"extensions:installFromGallery requires an extension identifier",
				)
			}
		)?
	);

	// `ExtensionInstall` owns the gallery-identifier branch (including
	// `properties.targetPlatform` selection), so hand it the original
	// `IGalleryExtension` envelope rather than a pre-downloaded URI. The
	// options object travels as `Args[1]`, the slot `Commit_Install` reads
	// `profileLocation` and `operation` from.
	let mut InstallArgs:Vec<Value> = vec![Extension.clone()];

	if Options.is_object() {
		InstallArgs.push(Options.clone());
	}

	ExtensionInstall::Fn::Fn(
		ApplicationHandle.clone(),

		RunTime.clone(),

		InstallArgs,
	)
	.await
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

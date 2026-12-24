//! # LibraryMountain::Environment::Core::MountainEnvironment::Types::MountainEnvironment::ScanExtensionDirectory: leaf

use std::sync::Arc;
// Import Air service client when Air integration is enabled
#[cfg(feature = "AirIntegration")]
use Air::Vine::Generated::air::{
	HealthCheckRequest,
	air_service_client::AirServiceClient,
};
use Common::{
	Authentication,
	Chat,
	Command::{Executor, Executor::Trait as _},
	Comments,
	Configuration,
	Configuration::{Inspector::Trait as _, Provider::Trait as _},
	CustomEditor,
	Debug,
	Decoration,
	Diagnostic,
	Diagnostic::Manager::Trait as _,
	Document,
	Document::Provider::Trait as _,
	Environment::{self, Requires},
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::Trait as _,
	FileSystem::{self, Reader, Watcher, Writer},
	IPC,
	IPC::Provider::Trait as _,
	Keybinding,
	Keybinding::Trait as _,
	LanguageFeature::Registry,
	LanguageModel,
	Localization,
	Notebook,
	Output,
	Output::Manager::Trait as _,
	Progress,
	Search,
	Search::Trait as _,
	Secret,
	Secret::Provider::Trait as _,
	SourceControlManagement,
	StatusBar,
	StatusBar::Provider::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
	Synchronization,
	Tasks,
	Terminal,
	Terminal::Provider::Trait as _,
	Testing,
	TreeView,
	TreeView::Provider::Trait as _,
	UriHandler,
	UserInterface::{Provider, Provider::Trait as _},
	Webview,
	Webview::Provider::Trait as _,
	Window,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry};
use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::{
			ApplicationState::Struct as ApplicationState,
			FeatureState::ExtensionMetadata,
		},
	},
	dev_log,
};
// Import the macro for generating trait implementations
// Note: Macros annotated with #[macro_export] are available at crate root
use crate::impl_provider;

use super::Struct as MountainEnvironment;
impl MountainEnvironment {
/// Scans a single directory for installed extensions.
	///
	/// Walks each direct subdirectory looking for `package.json`. Parsed
	/// packages are enriched with an `extensionLocation` field containing the
	/// canonical `file://` URL of the directory. Returns all successfully
	/// parsed packages; logs warnings
	/// for per-file read/parse failures without propagating them, while a
	/// directory or entry read failure returns `FileSystemIO`.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::FileSystemIO` when the directory or one of
	/// its entries cannot be read.
	pub(in crate::Environment::Core::MountainEnvironment) async fn ScanExtensionDirectory(
		&self,

		path:&std::path::PathBuf,
	) -> Result<Vec<serde_json::Value>, Error_Common::Enum> {
		use std::fs;

		let mut extensions = Vec::new();

		// Check if directory exists
		if !path.exists() || !path.is_dir() {
			dev_log!(
				"lifecycle",
				"warn: [ExtensionManagementService] Extension directory does \
				 not exist: {:?}",
				path
			);

			return Ok(extensions);
		}

		// Read directory contents
		let entries = fs::read_dir(path).map_err(|error| {
			Error_Common::Enum::FileSystemIO {
				Description:format!(
					"Failed to read extension directory: {}",
					error
				),
				Path:path.clone(),
			}
		})?;

		for entry in entries {
			let entry = entry.map_err(|error| {
				Error_Common::Enum::FileSystemIO {
					Description:format!(
						"Failed to read directory entry: {}",
						error
					),
					Path:path.clone(),
				}
			})?;

			let entry_path = entry.path();

			if entry_path.is_dir() {
				// Look for package.json in the extension directory
				let package_json_path = entry_path.join("package.json");

				if package_json_path.exists() {
					// Canonical `file://` URL string under the camelCase DTO key;
					// the previous PascalCase key was dropped by the DTO's
					// `rename_all = "camelCase"` deserialisation.
					let ExtensionLocation =
						crate::VSCode::base::common::uri::URI::file::URL::Fn(
							&entry_path,
						);

					match fs::read_to_string(&package_json_path) {
						Ok(content) => {
							match serde_json::from_str::<Value>(&content) {
								Ok(mut package_json) => {
									// Add extension location information
									match package_json.as_object_mut() {
										Some(obj) => {
											obj.insert(
												"extensionLocation".to_string(),
												Value::String(
													ExtensionLocation,
												),
											);
										},

										None => {},
									}

									extensions.push(package_json);

									dev_log!(
										"lifecycle",
										"[ExtensionManagementService] Found \
										 extension at: {:?}",
										entry_path
									);
								},

								Err(error) => {
									dev_log!(
										"lifecycle",
										"warn: [ExtensionManagementService] \
										 Failed to parse package.json at \
										 {:?}: {}",
										package_json_path,
										error
									);
								},
							}
						},

						Err(error) => {
							dev_log!(
								"lifecycle",
								"warn: [ExtensionManagementService] Failed to \
								 read package.json at {:?}: {}",
								package_json_path,
								error
							);
						},
					}
				}
			}
		}

		Ok(extensions)
	}
}

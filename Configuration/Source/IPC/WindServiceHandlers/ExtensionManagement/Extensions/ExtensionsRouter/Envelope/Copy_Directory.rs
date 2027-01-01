//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Envelope::Copy_Directory::Fn: Copy_Directory

/// Recursively copies `From` into `To`, creating `To` when missing.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) fn Fn(
	From:&std::path::Path,

	To:&std::path::Path,
) -> Result<(), String> {

	std::fs::create_dir_all(To).map_err(|Error| {
		format!("extensions:copyExtensions: create {}: {Error}", To.display())
	})?;

	let Entries = std::fs::read_dir(From).map_err(|Error| {
		format!("extensions:copyExtensions: read {}: {Error}", From.display())
	})?;

	for Entry in Entries.flatten() {
		let Source = Entry.path();

		let Target = To.join(Entry.file_name());

		match Entry.file_type() {
			Ok(Kind) if Kind.is_dir() => Fn(&Source, &Target)?,

			Ok(_) => {
				std::fs::copy(&Source, &Target).map_err(|Error| {
					format!(
						"extensions:copyExtensions: copy {}: {Error}",

						Source.display()
					)
				})?;
			},

			Err(Error) => {
				return Err(format!(
					"extensions:copyExtensions: stat {}: {Error}",

					Source.display()
				));
			},
		}
	}

	Ok(())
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

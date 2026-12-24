//! # LibraryMountain::ExtensionManagement::Scanner::Configuration::CollectDefaultConfigurations: CollectDefaultConfigurations

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::{
		DTO::Type,
		ReadDirectory::Fn as ReadDirectory,
		ReadFile::Fn as ReadFile,
	},
	Probe::ExtensionScan,
};
use futures::future::join_all;
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ApplicationState::Struct as ApplicationState,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use crate::ExtensionManagement::Scanner::Configuration::ProcessConfigurationProperties;

/// A helper function to extract default configuration values from all
/// scanned extensions.
///
/// # Errors
///
/// Returns `Error_Common::Enum::Unknown` when a circular configuration
/// reference is detected.
pub fn Fn(
	State:&ApplicationState,
) -> Result<Value, Error_Common::Enum> {
	let mut MergedDefaults = Map::new();

	let mut ScanError = None;

	let _ = State
		.Extension
		.ScannedExtensions
		.ScannedExtensions
		.scan::<String, ()>(.., |_, Extension| {
			match M!(Extension.Contributes.as_ref() |> Objected) {
				Some(contributes) => {
					match M!(
						contributes |> Key("configuration") |> Objected
					) {
						Some(configuration) => {
							match M!(
								configuration |> Key("properties") |> Objected
							) {
								Some(properties) => {
									// NESTED OBJECT HANDLING: Recursively
									// process configuration properties
									match super::ProcessConfigurationProperties::Fn(
										&mut MergedDefaults,
										"",
										properties,
										&mut Vec::new(),
									) {
										Err(Error) => {
											ScanError = Some(Error);

											return std::ops::ControlFlow::Break(());
										},

										Ok(_) => {},
									}
								},

								None => {},
							}
						},

						None => {},
					}
				},

				None => {},
			}

			std::ops::ControlFlow::Continue(())
		});

	match ScanError {
		Some(Error) => {
			return Err(Error);
		},

		None => {},
	}

	Ok(Value::Object(MergedDefaults))
}

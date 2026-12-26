//! # LibraryMountain::ExtensionManagement::Scanner::Nls::Read_NLS_File: Read_NLS_File

/// Parse one NLS JSON file into `{key → message}`. Entries can be bare strings
/// or `{message, comment}` objects - only `message` is kept. Returns `None`
/// when the file is absent, unreadable or not a JSON object.
pub(in crate::ExtensionManagement::Scanner) async fn Fn(
	RunTime:&Arc<ApplicationRunTime>,

	Path:&PathBuf,
) -> Option<Map<String, Value>> {

	let Content = match RunTime.Run(ReadFile(Path.clone())).await {
		Ok(Bytes) => Bytes,

		Err(_) => {
			return None;
		},
	};

	let Parsed:Value = match serde_json::from_slice(&Content) {
		Ok(Parsed) => Parsed,

		Err(Error) => {
			dev_log!(
				"nls",

				"warn: [LandFix:NLS] failed to parse {}: {}",

				Path.display(),

				Error
			);

			return None;
		},
	};

	let Object = Parsed.as_object()?;

	let mut Resolved = Map::with_capacity(Object.len());

	for (Key, RawValue) in Object {
		let Message = match RawValue.as_str() {
			Some(Text) => Some(Text.to_string()),

			None => {
				RawValue
					.get("message")
					.and_then(Value::as_str)
					.map(str::to_string)
			},
		};

		if let Some(Message) = Message {
			Resolved.insert(Key.clone(), Value::String(Message));
		}
	}

	Some(Resolved)
}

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

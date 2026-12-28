//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Zip::Path_From_Value::Fn: Path_From_Value

/// The filesystem path from a URI argument: a string (parsed as a `file://`
/// URL when it has that scheme, otherwise taken as a path) or an object with
/// a string `path`.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Value:&Value,
) -> Option<PathBuf> {

	let Raw = match Value {
		Value::String(Text) => Text.clone(),

		Other => Other.get("path")?.as_str()?.to_string(),
	};

	match url::Url::parse(&Raw) {
		Ok(Parsed) if Parsed.scheme() == "file" => {
			Parsed
				.to_file_path()
				.ok()
				.or_else(|| Some(PathBuf::from(Parsed.path())))
		},

		_ => {
			// A VS Code URI object carries its `path` in URI form; on Windows
			// that is `/C:/...`, which is not a filesystem path.
			#[cfg(windows)]
			{
				let Text = Raw.as_str();

				let Stripped = Hosted::Path::Strip_Drive_Root::Fn(Text);

				if Stripped.len() != Text.len() {
					return Some(PathBuf::from(Stripped));
				}
			}

			Some(PathBuf::from(Raw))
		},
	}
}

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };

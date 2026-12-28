//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Zip::Create_Zip_File::Fn: Create_Zip_File

/// `nativeHost:createZipFile(zipPath, files, options?)`: writes each entry
/// (inline `contents` or a `source` URI) into `zipPath` and answers
/// `{ skippedFiles }` for entries with a missing/unreadable source or a
/// refused/failed archive write; entries with an empty path are dropped
/// silently.
///
/// # Errors
///
/// Returns `Err` when argument 0 is not a usable path, when the target file
/// cannot be created, or when finishing the archive fails.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	let Target = Arguments
		.first()
		.and_then(super::Path_From_Value::Fn)
		.ok_or_else(|| String::from("createZipFile requires a zipPath"))?;

	if let Some(Parent) = Target.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				format!(
					"createZipFile: creating {} failed: {Error}",

					Parent.display()
				)
			})?;
		}
	}

	let mut Writer = zip::ZipWriter::new(
		std::fs::File::create(&Target).map_err(|Error| {
			format!(
				"createZipFile: creating {} failed: {Error}",

				Target.display()
			)
		})?,
	);

	let Options = zip::write::SimpleFileOptions::default()
		.compression_method(zip::CompressionMethod::Deflated);

	let mut Skipped:Vec<Value> = Vec::new();

	for Entry in {
		let Eliminated:Vec<Value> =
			M!(Arguments |> Key(1) |> Listed |> Clone |> Default);

		Eliminated
	} {
		let Path = M!(Owned(Entry, "path", ""));

		if Path.is_empty() {
			continue;
		}

		let Bytes:Vec<u8> = match Entry.get("contents") {
			Some(Value::String(Text)) => Text.as_bytes().to_vec(),

			_ => {
				let Source = match Entry
					.get("source")
					.and_then(super::Path_From_Value::Fn)

				{
					Some(Source) => Source,

					None => {
						Skipped.push(
							json!({ "error": "no source", "path": Path }),
						);

						continue;
					},
				};

				match std::fs::read(&Source) {
					Ok(Bytes) => Bytes,

					Err(Error) => {
						Skipped.push(
							json!({ "error": Error.to_string(), "path": Path }),
						);

						continue;
					},
				}
			},
		};

		if Writer.start_file(&Path, Options).is_err() {
			Skipped.push(
				json!({ "error": "archive entry refused", "path": Path }),
			);

			continue;
		}

		if Writer.write_all(&Bytes).is_err() {
			Skipped
				.push(json!({ "error": "archive write failed", "path": Path }));
		}
	}

	Writer.finish().map_err(|Error| {
		format!("createZipFile: finishing archive failed: {Error}")
	})?;

	Ok(json!({ "skippedFiles": Skipped }))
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

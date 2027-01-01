//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeDialog::ShowOpenDialog: open a native file or folder picker
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Args>) -> Result<Value, String>`: handles wire
//!   methods `nativeHost:showOpenDialog` (through
//!   `NativeHost::Shell::Dialog::ShowOpenDialog`) and
//!   `nativeDialog:showOpenDialog`; maps `properties` (`openDirectory`,
//!   `multiSelections`), `title`, `defaultPath` and `filters` onto the Tauri
//!   dialog plugin (filters applied only for file pickers) and returns `{
//!   canceled, filePaths }`.
//! - `MUST` treat an empty selection as `{ "canceled": true, "filePaths": [] }`
//!   and a non-empty selection as `{ "canceled": false, "filePaths": [...] }`.
//! - Refuses a join failure from the blocking dialog task by returning
//!   `"showOpenDialog join error: ..."` (mechanism: `Result`/`Context`).
//!
//! ## Limits
//!
//! - Honours only `openDirectory` and `multiSelections`; other VS Code dialog
//!   properties are ignored.
//! - Takes the last object argument as options and ignores any other arguments.
//! - Does not validate `defaultPath`; an invalid directory is passed to the
//!   dialog plugin.

/// Opens a native file or folder picker and returns the selection.
///
/// # Errors
///
/// Returns an error string when the blocking dialog task fails to join.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Args:Vec<Value>,
) -> Result<Value, String> {

	dev_log!("folder", "showOpenDialog: {:?}", Args);

	// Electron passes `(windowID, options)`; `options` is always the last
	// element regardless of how the renderer was invoked. Taking the last
	// object argument keeps this robust against an extra prefix arg.
	let Options = Args
		.iter()
		.rev()
		.find(|V| V.is_object())
		.cloned()
		.unwrap_or(Value::Null);

	let Properties:Vec<String> = M!(Options
		|> Key("properties")
		|> Listed
		|> Map(|Array| {
			Array
				.iter()
				.filter_map(|V| V.as_str().map(str::to_string))
				.collect()
		})
		|> Default);

	let IsFolder = Properties.iter().any(|P| P == "openDirectory");

	let IsMultiple = Properties.iter().any(|P| P == "multiSelections");

	let Title = M!(Texted(
		Options,

		"title",

		if IsFolder { "Open Folder" } else { "Open File" }
	))
	.to_string();

	let DefaultPath =
		M!(Options |> Key("defaultPath") |> Texted |> Map(str::to_string));

	let Filters = ParseDialogFilters(&Options);

	let Handle = ApplicationHandle.clone();

	let FiltersForThread = Filters.clone();

	let Selected = M!(Hosted::Execution::Spawn::Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || -> Vec<String> {
		let mut Builder = Handle.dialog().file().set_title(&Title);

		match DefaultPath.as_deref() {
			Some(Path) => {
				Builder = Builder.set_directory(Path);
			},

			None => {},
		}

		// Apply filters only for file pickers - Tauri returns an error on
		// folder pickers if filters are set on some platforms.
		if !IsFolder {
			for Filter in &FiltersForThread {
				let ExtRefs:Vec<&str> =
					Filter.Extensions.iter().map(String::as_str).collect();

				Builder = Builder.add_filter(&Filter.Name, &ExtRefs);
			}
		}

		if IsFolder {
			if IsMultiple {
				M!(Builder
					.blocking_pick_folders()
					|> Default)
				.into_iter()
				.map(|P| P.to_string())
				.collect()
			} else {
				M!(Builder
					.blocking_pick_folder()
					.map(|P| vec![P.to_string()])
					|> Default)
			}
		} else if IsMultiple {
			M!(Builder
				.blocking_pick_files()
				|> Default)
			.into_iter()
			.map(|P| P.to_string())
			.collect()
		} else {
			M!(Builder
				.blocking_pick_file()
				.map(|P| vec![P.to_string()])
				|> Default)
		}
	})
	.await
	.await
	|> Context("showOpenDialog join error"))?;

	use tauri_plugin_dialog::DialogExt;

	if Selected.is_empty() {
		dev_log!("folder", "showOpenDialog cancelled by user");

		Ok(json!({ "canceled": true, "filePaths": [] }))
	} else {
		dev_log!(
			"folder",

			"showOpenDialog selected {} path(s) (folder={}, multi={}, \
			 filters={})",
			Selected.len(),

			IsFolder,

			IsMultiple,

			Filters.len()
		);

		Ok(json!({ "canceled": false, "filePaths": Selected }))
	}
}

use serde_json::{Value, json};

use tauri::AppHandle;

use crate::{
	IPC::WindServiceHandlers::Native::NativeDialog::ParseDialogFilters::Fn as ParseDialogFilters,
	dev_log,
};

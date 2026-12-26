//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Configuration: `config` snapshot
//!
//! ## Contract
//!
//! - `Resolve(<State>) -> Layer`: resolves the real workspace configuration
//!   layer. Order: (1) the in-memory
//!   `ApplicationState.Configuration.GetWorkSpaceConfiguration()` slot when it
//!   holds keys (`source:"state"`); (2) otherwise the workspace settings file:
//!   `Workspace.GetConfigurationPath()` when set, else the first workspace
//!   folder's `.vscode/settings.json` (`source:"file"`); (3) when neither is
//!   readable, `value:{}`, `source:"unavailable"` and an explicit `reason` (no
//!   folder open, file missing, not plain JSON, not an object).
//! - `Fn() -> String`: answers `ok {"global":<json>,"workspace":<json>,
//!   "memory":<json>,"workspace_source","workspace_path","workspace_reason",
//!   "note"}` where `global` is the effective merged cascade (Default -> User
//!   -> Workspace -> single-folder `.vscode/settings.json` -> Memory, stored by
//!   `ConfigurationProvider::Loading::Load::Fn` in `GlobalConfiguration`),
//!   `workspace` is the workspace layer only and `memory` is the process-local
//!   override layer.
//! - Refuses a missing handle or unmanaged `ApplicationState` with `not_ready`.
//!
//! ## Why: Mountain's `ConfigurationState.WorkspaceConfiguration` slot is
//! only written by `SetWorkSpaceConfiguration`, which nothing in Mountain
//! calls, and `Workspace.GetConfigurationPath()` is never set; the loader
//! merges workspace settings straight into `GlobalConfiguration`. Reporting
//! the raw slot as `workspace` was therefore always `{}` even when workspace
//! settings were loaded, so this leaf reads the slot, then the real file.
//!
//! ## Limits
//!
//! - Read-only clones; the reply can be large on a full workbench, bounded only
//!   by the 1 MiB request-line cap on input (replies have no cap).
//! - The file fallback reads the first workspace folder's
//!   `.vscode/settings.json` only; multi-root folder-scoped settings are
//!   applied per read by Mountain and are not enumerated here.
//! - Settings files are parsed with `serde_json`, the same parser Mountain's
//!   loader uses; JSONC comments make the file unreadable for both and are
//!   reported as an explicit `unavailable` reason rather than an empty object.
//! - The file is read on each call (no cache), so the snapshot reflects the
//!   current disk content.

/// One resolved workspace configuration layer plus its provenance.
pub struct Layer {

	/// Workspace-layer settings (object), or `{}` when unavailable.
	pub Value:Value,

	/// `state`, `file` or `unavailable`.
	pub Source:&'static str,

	/// Settings file path used or considered, when known.
	pub Path:Option<String>,

	/// Why the workspace layer is unavailable, when it is.
	pub Reason:Option<String>,
}

/// Resolves the workspace configuration layer from state or the settings file.
pub fn Resolve(State:&ApplicationState) -> Layer {

	let Configuration = &State.Configuration;

	let StateLayer = Configuration.GetWorkSpaceConfiguration();

	let StateHasKeys =
		StateLayer.as_object().map(|Each| !Each.is_empty()).unwrap_or(false);

	let StatePath = State.Workspace.GetConfigurationPath();

	if StateHasKeys {
		return Layer {
			Value:StateLayer,

			Source:"state",

			Path:StatePath.map(|Each| Each.display().to_string()),

			Reason:None,
		};
	}

	let Path = StatePath.or_else(|| {
		let mut Folders = State.Workspace.GetWorkSpaceFolders();

		Folders.sort_by_key(|Folder| Folder.Index);

		Folders
			.first()
			.and_then(|Folder| Folder.URI.to_file_path().ok())
			.map(|Folder| Folder.join(".vscode").join("settings.json"))
	});

	let Some(Path) = Path else {
		return Layer {
			Value:json!({}),

			Source:"unavailable",

			Path:None,

			Reason:Some(String::from(
				"unavailable: no workspace folder is open and ApplicationState \
				 has no configuration path; the workspace layer is not loaded",
			)),
		};
	};

	let PathText = Path.display().to_string();

	match std::fs::read_to_string(&Path) {
		Ok(Text) => {
			match ParseSettings(&Text) {
				Ok(Parsed) => {
					Layer {
						Value:Parsed,

						Source:"file",

						Path:Some(PathText),

						Reason:None,
					}
				},

				Err(Why) => {
					Layer {
						Value:json!({}),

						Source:"unavailable",

						Path:Some(PathText.clone()),

						Reason:Some(format!(
							"unavailable: workspace settings at {PathText} {Why}"
						)),
					}
				},
			}
		},

		Err(Error) => {
			Layer {
				Value:json!({}),

				Source:"unavailable",

				Path:Some(PathText.clone()),

				Reason:Some(format!(
					"unavailable: cannot read workspace settings at {PathText}: {Error}"
				)),
			}
		},
	}
}

/// Parses workspace settings text with the same JSON parser Mountain's loader
/// uses; returns the settings object or an explicit reason why it is unusable.
pub fn ParseSettings(Text:&str) -> Result<Value, String> {

	match serde_json::from_str::<Value>(Text) {
		Ok(Value::Object(Map)) => Ok(Value::Object(Map)),

		Ok(_) => Err(String::from("are not a JSON object")),

		Err(Error) => {
			Err(format!(
				"are not plain JSON ({Error}); Mountain's loader reads the same file \
			 with serde_json and ignores JSONC comments"
			))
		},
	}
}

/// Answers the `config` / `configuration` form.
pub fn Fn() -> String {

	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Configuration = &State.Configuration;

	let Layer = Resolve(&State);

	Reply::Ok(json!({
		"global": Configuration.GetGlobalConfiguration(),
		"memory": Configuration.GetMemoryConfiguration(),
		"note": "global is the effective merged cascade (Default -> User -> \
		 Workspace -> single-folder .vscode/settings.json -> Memory); \
		 workspace is the workspace layer only (ApplicationState slot when \
		 populated, else the workspace settings file); memory is the \
		 process-local override layer",
		"workspace": Layer.Value,
		"workspace_path": Layer.Path,
		"workspace_reason": Layer.Reason,
		"workspace_source": Layer.Source,
	}))
}

use serde_json::{Value, json};

use crate::ApplicationState::State::ApplicationState::Struct as ApplicationState;

use super::super::super::Reply;

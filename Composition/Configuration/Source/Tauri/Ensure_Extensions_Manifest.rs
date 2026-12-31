//! # MountainComposition::Tauri::Ensure_Extensions_Manifest: Refuse a missing `extensions.manifest.json` before `tauri_build::build()`

/// Refuse a missing `extensions.manifest.json` before `tauri_build::build()`
/// validates resource paths.
///
/// The manifest is a `Rest server` artefact: Rest writes it into its tree from
/// the extensions it placed. A consumer does not fabricate a stub into another
/// Element's `Target` - that hides a missing producer run behind an empty list
/// and makes the two owners disagree. The build stops by name instead, naming
/// the producer to run.
///
/// # Panics
///
/// Panics when no Tauri `Host_Entry` places `extensions.manifest.json` or when
/// the manifest file does not exist at its resolved path.
pub(crate) fn Fn() {
	let Rows = Common::Bundle::ResourceTable::Collect::From_Host("Tauri").Rows;

	let Row = M!(Let_Some(
		Rows.iter().find(|Each| Each.Destination == "extensions.manifest.json"),
		Row,
		{
			panic!(
				"no Tauri Host_Entry places extensions.manifest.json in the \
				 compiled-in host facts"
			);
		}
	));

	let Manifest = std::path::PathBuf::from(
		Common::Bundle::ResourceKey::Fn(&Row.Source),
	);

	if !Manifest.exists() {
		panic!(
			"extensions.manifest.json is missing at {}: run `Rest server` (or \
			 `Maintain Build`) before building Mountain; the build does not \
			 fabricate a stub into another Element's Target",
			Manifest.display()
		);
	}
}

use std::{
	fs::read_to_string,
	path::{Path, PathBuf},
};

use serde::Serialize;
use serde_json::Value;
use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Ensure_Extensions_Manifest;
use crate::{
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Tauri::{
		Configure_Tauri::Fn as Configure_Tauri,
		Copy_Or_Replace::Fn as Copy_Or_Replace,
		Materialize_Static_Application_At::Fn as Materialize_Static_Application_At,
		Prepare_Frontend::Fn as Prepare_Frontend,
	},
};

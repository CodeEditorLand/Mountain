//! # MountainComposition::Tauri::Prepare_Frontend: Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks

/// Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks
/// `frontendDist`. Tauri validates the asset directory before Cargo runs the
/// Mountain build script, so the CLI must prepare the private frontend after
/// Sky has built `Sky/Target` and before it starts `tauri build`. The build
/// script refreshes the same directory during compilation.
pub(crate) fn Fn(
	LandRoot:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	Materialize_Static_Application_At(&LandRoot.join("Element/Mountain"))
}

use std::{
	fs::read_to_string,
	path::{Path, PathBuf},
};

use serde::Serialize;
use serde_json::Value;
use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Prepare_Frontend;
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
		Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest,
		Materialize_Static_Application_At::Fn as Materialize_Static_Application_At,
	},
};

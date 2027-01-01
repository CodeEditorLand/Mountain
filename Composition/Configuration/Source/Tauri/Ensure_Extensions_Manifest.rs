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

	let Some(Row) =
		Rows.iter().find(|Each| Each.Destination == "extensions.manifest.json")

	else {
		panic!(
			"no Tauri Host_Entry places extensions.manifest.json in the \
			 compiled-in host facts"
		);
	};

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

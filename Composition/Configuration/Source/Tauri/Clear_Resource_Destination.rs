//! # MountainComposition::Tauri::Clear_Resource_Destination: clear the additive Tauri resource copy destination

/// Clear the additive Tauri resource copy destination (`Target/<tier>/Static`)
/// before Tauri copies the current resource map into it.
///
/// Tauri copies every `bundle.resources` entry into the Cargo target directory
/// on each build and never removes files an earlier build left behind. A stale
/// `Static/extensions` tree then shadows the freshly placed packages (an old
/// nested `vscode-languageserver-protocol` previously broke the HTML language
/// server). `Static` is exclusively that copy destination: Rest's compiled
/// tree and Sky's `Target/Static` are its sources, so clearing it before Tauri
/// starts is safe and the current tree is copied back by the build.
///
/// Returns the directories removed. A missing destination is skipped.
pub(crate) fn Fn(
	LandRoot:&std::path::Path,

	Debug:bool,
) -> Result<Vec<std::path::PathBuf>, String> {

	let Tier = match Debug {
		true => "debug",

		false => "release",
	};

	let mut Removed = Vec::new();

	for Candidate in [
		LandRoot
			.join(Common::Profile::Layout::Build::TargetDirectory::Const)
			.join(Tier)
			.join("Static"),

		LandRoot.join("Element/Mountain/Target").join(Tier).join("Static"),
	] {
		if !Candidate.is_dir() {
			continue;
		}

		std::fs::remove_dir_all(&Candidate).map_err(|Cause| {
			format!(
				"cannot clear stale Tauri resource destination {}: {Cause}",

				Candidate.display()
			)
		})?;

		Removed.push(Candidate);
	}

	Ok(Removed)
}

/// Clear the stale resource destinations and report each removed directory.
pub fn Report(
	LandRoot:&std::path::Path,

	Debug:bool,
) -> Result<(), String> {

	for Each in Fn(LandRoot, Debug)? {
		println!(
			"Cleared stale Tauri resource destination: {}",

			Each.display()
		);
	}

	Ok(())
}

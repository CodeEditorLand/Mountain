//! # Build::Walk: compile every TypeScript script under one directory

/// Compile every `.ts`/`.cts` under one directory, descending into
/// subdirectories.
pub(super) fn Fn(
	Root:&Path,

	Dir:&Path,

	Target:&Path,
) -> Result<(), Box<dyn std::error::Error>> {
	for Each in std::fs::read_dir(Dir)? {
		let Each = Each?;

		let Path = Each.path();

		if Path.is_dir() {
			Fn(Root, &Path, Target)?;

			continue;
		}

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		// `.ts` is a module script; `.cts` is a fragment placed inside a
		// function body, where a top-level `return` is valid in CommonJS but
		// rejected in an ECMAScript module.
		if Extension != Some("ts") && Extension != Some("cts") {
			continue;
		}

		let Out = Target.join(Path.strip_prefix(Root)?).with_extension("js");

		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		println!("cargo:rerun-if-changed={}", Path.display());

		let Code = Transpile::Fn(&Path)?;

		std::fs::write(&Out, Code)?;
	}

	Ok(())
}

use std::path::Path;

use super::Transpile;

//! # LibraryMountain::Tile::Path_Errors: manual tile path check

/// Checks every manual tile's surface id against the `Path` scheme.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(MountainRoot:&std::path::Path) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Surface in crate::Tile::Registry::Tiles::Const {
		let Relative = crate::Path::Files::SourceFile::Fn(Surface);

		if !MountainRoot.join(&Relative).is_file() {
			Out.push(format!(
				"{}: missing manual tile file: {}",

				Surface, Relative
			));

			continue;
		}

		match crate::Path::Extract::FromSource::Fn(&Relative) {
			Some(Round) if Round == Surface => {},

			_ => {
				Out.push(format!(
					"{}: {} does not round-trip through Path::FromSource",

					Surface, Relative
				))
			},
		}
	}

	Out
}

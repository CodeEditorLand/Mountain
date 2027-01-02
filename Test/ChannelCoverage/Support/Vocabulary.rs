//! # LibraryMountain::Test::ChannelCoverage::Support::Vocabulary: shared test helper

/// Parses `pub const Const: &str = "value";` rows from every `.rs` leaf under
/// `Dir`, keyed by the leaf path below `Dir` joined with `::` (allowing line
/// breaks between `=` and the string literal).
pub fn Fn(Dir: &Path) -> Vec<(String, String)> {
	let mut Out = Vec::new();

	Collect(Dir, Dir, &mut Out);

	Out
}

/// Collect the `Const` string literals of every `.rs` leaf under `At`.
fn Collect(Root: &Path, At: &Path, Out: &mut Vec<(String, String)>) {
	let Ok(Entries) = std::fs::read_dir(At) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Collect(Root, &Path, Out);

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Ok(Relative) = Path.strip_prefix(Root) else {
			continue;
		};

		let Stem = Relative.with_extension("");

		let Segments: Vec<String> = Stem
			.components()
			.filter_map(|Each| {
				Each.as_os_str().to_str().map(str::to_string)
			})
			.collect();

		if Segments.is_empty() {
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		let Marker = "pub const Const: &str =";

		let Some(At) = Text.find(Marker) else {
			continue;
		};

		let After = Text[At + Marker.len()..].trim_start();

		let Some(Value) = After.strip_prefix('"') else {
			continue;
		};

		let Some(End) = Value.find('"') else {
			continue;
		};

		Out.push((Segments.join("::"), Value[..End].to_string()));
	}
}

use std::path::Path;

use LibraryMountain::IPC::ChannelServer::Registry;

use crate::Support::{
	Commands::Fn as Commands,
	Handler_Sources::Fn as Handler_Sources,
	Starts_With_Prefixes::Fn as Starts_With_Prefixes,
};

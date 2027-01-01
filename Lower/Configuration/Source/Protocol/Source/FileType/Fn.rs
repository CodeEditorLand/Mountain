//! # Protocol::Source::FileType::Fn: the declared members, in source order.

/// The declared members, in source order.
pub fn Fn(Editor: &Path) -> Result<Vec<SourceFileType>, Vec<String>> {
	let Path = Editor.join(SOURCE);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let mut Inside = false;

	let mut Out: Vec<SourceFileType> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Inside {
			false => {
				match Trimmed.contains("export enum FileType") {
					true => Inside = true,

					false => {},
				}
			},

			true => {
				match Trimmed.starts_with('}') {
					true => break,

					false => {},
				}

				let At = M!(Take_Some_Or(Trimmed.find(" = "), Each, continue));

				let Name = Trimmed[..At].trim();

				let Value =
					Trimmed[At + 3..].trim().trim_end_matches(',').trim();

				let Value =
					M!(Take_Ok_Or(Value.parse::<u32>(), Each, _, continue));

				match Name.is_empty() || Name.contains(' ') {
					true => {},

					false => {
						Out.push(SourceFileType {
							Name: Name.to_string(),
							Value,
						});
					},
				}
			},
		}
	}

	match Out.is_empty() {
		true => {
			Err(vec![format!("`{SOURCE}` declares no readable `FileType`")])
		},

		false => Ok(Out),
	}
}

use std::path::Path;

use super::{Source::Const as SOURCE, Struct::SourceFileType};

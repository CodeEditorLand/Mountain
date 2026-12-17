//! # Protocol::FileType: the `IStat` type bits, from their declaration
//!
//! ## What this is
//!
//! The variants and values of VS Code's `FileType` enum, read from the pinned
//! `vscode.d.ts` by block rather than by name.
//!
//! ## Why it exists
//!
//! Mountain emits `IStat.type` as bare numbers (`64` for a symlink, `2` for a
//! directory, `1` otherwise). Those numbers are an external contract, so they
//! must match the declaration the consumer reads - and the declaration has to
//! be found by its enum, not by matching `File =`. The same file declares
//! `File = 0` in one enum and `File = 16` in another; a name-matching scan
//! would silently take the wrong number.
//!
//! ## What it refuses
//!
//! - A name match: the enum is located by its declaration and read to its
//!   closing brace.
//! - A partial read: an enum with no readable member is an error.
//! - A value claim: the record states the declared numbers; whether Mountain's
//!   encoder uses them is a separate comparison.

use std::path::Path;

/// The declaration, relative to the Editor root.
pub const SOURCE:&str = "src/vscode-dts/vscode.d.ts";

/// One member of the enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The variant name.
	pub Name:String,

	/// The declared value.
	pub Value:u32,
}

/// The declared members, in source order.
pub fn Fn(Editor:&Path) -> Result<Vec<Struct>, Vec<String>> {

	let Path = Editor.join(SOURCE);

	let Text = match std::fs::read_to_string(&Path) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{}: {Each}", Path.display())]);
		},
	};

	let mut Inside = false;

	let mut Out:Vec<Struct> = Vec::new();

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

				let At = match Trimmed.find(" = ") {
					Some(Each) => Each,

					None => continue,
				};

				let Name = Trimmed[..At].trim();

				let Value =
					Trimmed[At + 3..].trim().trim_end_matches(',').trim();

				let Value = match Value.parse::<u32>() {
					Ok(Each) => Each,

					Err(_) => continue,
				};

				match Name.is_empty() || Name.contains(' ') {
					true => {},

					false => {
						Out.push(Struct { Name:Name.to_string(), Value });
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

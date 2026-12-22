//! # Protocol::FileType: the `IStat` type bits, from their declaration
//!
//! ## Contract
//!
//! - `Fn(Editor) -> Result<Vec<Struct>, Vec<String>>`: reads the `export enum
//!   FileType` block of `vscode.d.ts` under `Editor` and returns each `Name =
//!   <u32>` member in source order.
//! - `MUST` locate the enum by its declaration and read to its closing brace,
//!   not by matching a member name: the same file declares `File = 0` in one
//!   enum and `File = 16` in another.
//! - Refuses an enum with no readable member, and an unreadable declaration
//!   file, by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - States the declared numbers only; whether Mountain's encoder emits them is
//!   a separate comparison.
//! - A member whose value does not parse as `u32`, or whose name contains a
//!   space, is skipped rather than reported.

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

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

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

				let At = M!(Take_Some_Or(Trimmed.find(" = "), Each, continue));

				let Name = Trimmed[..At].trim();

				let Value =
					Trimmed[At + 3..].trim().trim_end_matches(',').trim();

				let Value =
					M!(Take_Ok_Or(Value.parse::<u32>(), Each, _, continue));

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

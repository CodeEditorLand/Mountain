//! # MountainComposition::Fact::Agent::Fn: Render the generated module from the typed store rows.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/AgentDirectories.rs` from the typed
//!   `Store::Upstream::PromptLocation` rows of `At` (`Target/Knowledge.redb`)
//!   as one shared `STRINGS` pool plus packed `u16`/`bool` columns and a
//!   `const fn Build_Rows` builder; the public `Row`, `Rows`, `Enabled`,
//!   `Creatable` and `Benign` declarations are pretty-printed through
//!   `Hosted::Code::Pretty`.
//! - `MUST` keep the fact rows followed by
//!   `Common::Agent::Directory::Table::Extras`, deriving `Create`, `Toggle` and
//!   `Benign` through the shared `Common::Agent::Directory` policy.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitAgentDirectories` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.
//! - The public declarations are pretty-printed; the compact table text is
//!   emitted deterministically after them so the row pool never depends on
//!   prettyplease reflow.

/// Render the generated module from the typed store rows.
///
/// # Errors
///
/// Returns a message naming the store when the rows cannot be read.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Typed = Store::Upstream::PromptLocation::Read(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let Parsed:Vec<Common::Agent::Directory::Type::Row::TypeRowRow> = Typed
		.into_iter()
		.map(|Each| {
			Common::Agent::Directory::Type::Row::TypeRowRow {
				Family:Each.Family,

				Name:Each.Name,

				Path:Each.Path,

				Source:Each.Source,

				Storage:Each.Storage,

				Origin:Each.Origin,
			}
		})
		.collect();

	let mut Entries:Vec<(String, bool, String, String, String)> = Vec::new();

	for Each in &Parsed {
		let (Create, Toggle) = Common::Agent::Directory::Policy::Create::Fn(
			&Each.Family,
			&Each.Source,
		);

		let Path = Each.Path.strip_prefix("~/").unwrap_or(&Each.Path);

		Entries.push((
			Path.to_string(),

			Create,

			Path.to_string(),

			Toggle.to_string(),

			Each.Origin.clone(),
		));
	}

	for Each in Common::Agent::Directory::Table::Extras::Const {
		Entries.push((
			Each.Path.to_string(),

			false,

			Each.Path.to_string(),

			Each.Toggle.to_string(),

			Common::Agent::Directory::Table::Origin_Extras::Const.to_string(),
		));
	}

	let mut Pool:Vec<String> = Vec::new();

	let mut Paths:Vec<u16> = Vec::with_capacity(Entries.len());

	let mut Benign:Vec<u16> = Vec::with_capacity(Entries.len());

	let mut Toggle:Vec<u16> = Vec::with_capacity(Entries.len());

	let mut Origin:Vec<u16> = Vec::with_capacity(Entries.len());

	let mut Create:Vec<bool> = Vec::with_capacity(Entries.len());

	for Each in &Entries {
		Paths.push(Intern(&mut Pool, &Each.0));

		Benign.push(Intern(&mut Pool, &Each.2));

		Toggle.push(Intern(&mut Pool, &Each.3));

		Origin.push(Intern(&mut Pool, &Each.4));

		Create.push(Each.1);
	}

	let mut Text = Hosted::Code::Pretty::Fn(
		quote! {
			#[derive(Clone, Copy, Debug)]
			pub struct Row {
				pub Path: &'static str,
				pub Create: bool,
				pub Benign: &'static str,
				pub Toggle: &'static str,
				pub Origin: &'static str,
			}

			pub const Rows:&[Row] = &Build_Rows();

			/// Whether one row is switched on (the one toggle parser).
			pub fn Enabled(Row: &Row) -> bool {
				Common::Agent::Directory::Policy::Enabled::Fn(Row.Toggle)
			}

			/// The startup directories: enabled rows with `Create`.
			pub fn Creatable() -> Vec<&'static Row> {
				Rows.iter().filter(|Row| Row.Create && Enabled(Row)).collect()
			}

			/// The benign-`ENOENT` substrings of the agent family.
			pub fn Benign() -> impl Iterator<Item = &'static str> {
				Rows.iter().map(|Row| Row.Benign).filter(|Each| !Each.is_empty())
			}
		},
		"// Agent and prompt directories derived by Maintain Build Mountain from \
		 Rest's\n// promptLocations fact and Common::Agent::Directory policy.\n",
	);

	let Count = Entries.len();

	let _ = write!(
		Text,
		"\n/// Shared agent directory string pool.\nconst STRINGS: &[&str] = &[\n"
	);

	for Value in &Pool {
		let _ = writeln!(Text, "\t{},", Quote(Value));
	}

	Text.push_str("];\n\n");

	for (Name, Values) in [
		("ROW_PATH", &Paths),
		("ROW_BENIGN", &Benign),
		("ROW_TOGGLE", &Toggle),
		("ROW_ORIGIN", &Origin),
	] {
		let _ = write!(
			Text,
			"/// Packed column {Name} in row order.\nconst {Name}: &[u16] = &[\n"
		);

		Push_Column(&mut Text, Values);

		Text.push_str("];\n\n");
	}

	Text.push_str("/// Packed column ROW_CREATE in row order.\nconst ROW_CREATE: &[bool] = &[\n");

	Push_Column(&mut Text, &Create);

	Text.push_str("];\n\n");

	Text.push_str("const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let _ = write!(
		Text,
		"const fn Build_Rows() -> [Row; {Count}] {{\n\tlet mut Built: [Row; {Count}] = [Row {{\n\t\tPath: \"\",\n\t\tCreate: false,\n\t\tBenign: \"\",\n\t\tToggle: \"\",\n\t\tOrigin: \"\",\n\t}}; {Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Count} {{\n\t\tBuilt[Index] = Row {{\n\t\t\tPath: Text(STRINGS, ROW_PATH, Index),\n\t\t\tCreate: ROW_CREATE[Index],\n\t\t\tBenign: Text(STRINGS, ROW_BENIGN, Index),\n\t\t\tToggle: Text(STRINGS, ROW_TOGGLE, Index),\n\t\t\tOrigin: Text(STRINGS, ROW_ORIGIN, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tBuilt\n}}\n"
	);

	Ok(Text)
}

/// Quote one string as a Rust string literal.
fn Quote(Text:&str) -> String { format!("{Text:?}") }

/// Intern one string into the shared pool and return its `u16` index.
fn Intern(Pool:&mut Vec<String>, Text:&str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| Each == Text) {
		return Index as u16;
	}

	Pool.push(Text.to_string());

	(Pool.len() - 1) as u16
}

/// Append one packed column, sixteen values per line.
fn Push_Column<T:std::fmt::Display>(Text:&mut String, Values:&[T]) {
	for Chunk in Values.chunks(16) {
		let Line:Vec<String> = Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Text, "\t{},", Line.join(", "));
	}
}

use std::{
	fmt::Write as _,
	path::{Path, PathBuf},
};

use Compositional::Build::Build::BuildBuild as Build;
use quote::quote;

use crate::{
	Fact::Agent::{
		EmitAgentDirectories::Fn as EmitAgentDirectories,
		Facts::Const as Facts,
		File::Const as File,
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
};

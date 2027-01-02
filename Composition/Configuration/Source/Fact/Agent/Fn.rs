//! # MountainComposition::Fact::Agent::Fn: Render the generated module from the typed store rows.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/AgentDirectories.rs` from the typed
//!   `Store::Upstream::PromptLocation` rows of `At` (`Target/Knowledge.redb`)
//!   as one shared `STRINGS` pool plus packed `u16`/`bool` columns and a `const
//!   fn Build_Rows` builder; the whole module is built as `quote!` tokens and
//!   printed through `Hosted::Code::Pretty`.
//! - `MUST` keep the fact rows followed by
//!   `Common::Agent::Directory::Table::Extras`, deriving `Create`, `Toggle` and
//!   `Benign` through the shared `Common::Agent::Directory` policy.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitAgentDirectories` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.
//! - The table block and the public declarations are formatted together by
//!   `prettyplease`; no part of the module is assembled as text.

/// Render the generated module from the typed store rows.
///
/// # Errors
///
/// Returns a message naming the store when the rows cannot be read.
pub(crate) fn Fn(At: &Path) -> Result<String, String> {
	let Typed = Store::Upstream::PromptLocation::Read(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let Parsed: Vec<Common::Agent::Directory::Type::Row::TypeRowRow> = Typed
		.into_iter()
		.map(|Each| {
			Common::Agent::Directory::Type::Row::TypeRowRow {
				Family: Each.Family,

				Name: Each.Name,

				Path: Each.Path,

				Source: Each.Source,

				Storage: Each.Storage,

				Origin: Each.Origin,
			}
		})
		.collect();

	let mut Entries: Vec<(String, bool, String, String, String)> = Vec::new();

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

	let mut Pool: Vec<String> = Vec::new();

	let mut Paths: Vec<u16> = Vec::with_capacity(Entries.len());

	let mut Benign: Vec<u16> = Vec::with_capacity(Entries.len());

	let mut Toggle: Vec<u16> = Vec::with_capacity(Entries.len());

	let mut Origin: Vec<u16> = Vec::with_capacity(Entries.len());

	let mut Create: Vec<bool> = Vec::with_capacity(Entries.len());

	for Each in &Entries {
		Paths.push(Intern(&mut Pool, &Each.0));

		Benign.push(Intern(&mut Pool, &Each.2));

		Toggle.push(Intern(&mut Pool, &Each.3));

		Origin.push(Intern(&mut Pool, &Each.4));

		Create.push(Each.1);
	}

	let Strings: Vec<&str> = Pool.iter().map(String::as_str).collect();

	let Path_Column: Vec<Literal> =
		Paths.iter().map(|Each| Literal::u16_unsuffixed(*Each)).collect();

	let Benign_Column: Vec<Literal> =
		Benign.iter().map(|Each| Literal::u16_unsuffixed(*Each)).collect();

	let Toggle_Column: Vec<Literal> =
		Toggle.iter().map(|Each| Literal::u16_unsuffixed(*Each)).collect();

	let Origin_Column: Vec<Literal> =
		Origin.iter().map(|Each| Literal::u16_unsuffixed(*Each)).collect();

	let Count = Literal::usize_unsuffixed(Entries.len());

	let Tokens = quote! {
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

		/// Shared agent directory string pool.
		const STRINGS: &[&str] = &[#(#Strings),*];

		/// Packed column ROW_PATH in row order.
		const ROW_PATH: &[u16] = &[#(#Path_Column),*];

		/// Packed column ROW_BENIGN in row order.
		const ROW_BENIGN: &[u16] = &[#(#Benign_Column),*];

		/// Packed column ROW_TOGGLE in row order.
		const ROW_TOGGLE: &[u16] = &[#(#Toggle_Column),*];

		/// Packed column ROW_ORIGIN in row order.
		const ROW_ORIGIN: &[u16] = &[#(#Origin_Column),*];

		/// Packed column ROW_CREATE in row order.
		const ROW_CREATE: &[bool] = &[#(#Create),*];

		const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {
			Pool[Column[Index] as usize]
		}

		const fn Build_Rows() -> [Row; #Count] {
			let mut Built: [Row; #Count] = [Row {
				Path: "",

				Create: false,

				Benign: "",

				Toggle: "",

				Origin: "",
			}; #Count];

			let mut Index = 0usize;

			while Index < #Count {
				Built[Index] = Row {
					Path: Text(STRINGS, ROW_PATH, Index),

					Create: ROW_CREATE[Index],

					Benign: Text(STRINGS, ROW_BENIGN, Index),

					Toggle: Text(STRINGS, ROW_TOGGLE, Index),

					Origin: Text(STRINGS, ROW_ORIGIN, Index),
				};

				Index += 1;
			}

			Built
		}
	};

	Ok(Hosted::Code::Pretty::Fn(
		Tokens,
		"// # Surface::AgentDirectories: agent and prompt directories derived from the Rest `promptLocations` fact\n\
		 //\n\
		 // ## Contract\n\
		 //\n\
		 // - `Rows`: the fact rows followed by `Common::Agent::Directory::Table::Extras`, with `Create`, `Toggle` and `Benign` derived through the shared `Common::Agent::Directory` policy; a leading `~/` is stripped from each fact path.\n\
		 // - `Enabled` is whether one row's toggle is switched on; `Creatable` are the enabled rows with `Create`; `Benign` are the non-empty benign-`ENOENT` substrings.\n\
		 // - `MUST NOT` be edited by hand: `Maintain Build Mountain` rewrites the file from Rest's `promptLocations` fact and `Common::Agent::Directory` policy.\n\
		 //\n\
		 // ## Limits\n\
		 //\n\
		 // - Only as current as the last build; an unreadable store fails the build.\n"
	))
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern(Pool: &mut Vec<String>, Text: &str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| Each == Text) {
		return Index as u16;
	}

	Pool.push(Text.to_string());

	(Pool.len() - 1) as u16
}

use std::{fmt::Write as _, path::Path};

use proc_macro2::Literal;
use quote::quote;

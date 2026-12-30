//! # MountainComposition::Fact::Agent::Fn: Render the generated module from the typed store rows.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/AgentDirectories.rs` from the typed
//!   `Store::Upstream::PromptLocation` rows of `At` (`Target/Knowledge.redb`)
//!   as `quote!` tokens printed through `Hosted::Code::Pretty`.
//! - `MUST` keep the fact rows followed by
//!   `Common::Agent::Directory::Table::Extras`, deriving `Create`, `Toggle` and
//!   `Benign` through the shared `Common::Agent::Directory` policy.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitAgentDirectories` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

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

	let Parsed:Vec<Common::Agent::Directory::Type::Row::Struct> = Typed
		.into_iter()
		.map(|Each| {
			Common::Agent::Directory::Type::Row::Struct {
				Family:Each.Family,

				Name:Each.Name,

				Path:Each.Path,

				Source:Each.Source,

				Storage:Each.Storage,

				Origin:Each.Origin,
			}
		})
		.collect();

	let mut Rows:Vec<TokenStream> = Vec::new();

	for Each in &Parsed {
		let (Create, Toggle) = Common::Agent::Directory::Policy::Create::Fn(
			&Each.Family,
			&Each.Source,
		);

		let Path = Each.Path.strip_prefix("~/").unwrap_or(&Each.Path);

		let Origin = Each.Origin.as_str();

		Rows.push(quote! {
			Row {
				Path: #Path,
				Create: #Create,
				Benign: #Path,
				Toggle: #Toggle,
				Origin: #Origin,
			}
		});
	}

	for Each in Common::Agent::Directory::Table::Extras::Const {
		let Path = Each.Path;

		let Toggle = Each.Toggle;

		let Origin = Common::Agent::Directory::Table::Origin_Extras::Const;

		Rows.push(quote! {
			Row {
				Path: #Path,
				Create: false,
				Benign: #Path,
				Toggle: #Toggle,
				Origin: #Origin,
			}
		});
	}

	Ok(Hosted::Code::Pretty::Fn(
		quote! {
			pub struct Row {
				pub Path: &'static str,
				pub Create: bool,
				pub Benign: &'static str,
				pub Toggle: &'static str,
				pub Origin: &'static str,
			}

			pub const Rows: &[Row] = &[#(#Rows),*];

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
	))
}

use std::{
	fmt::Write as _,
	path::{Path, PathBuf},
};

use Compositional::Build::Build::Struct as Build;
use proc_macro2::TokenStream;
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

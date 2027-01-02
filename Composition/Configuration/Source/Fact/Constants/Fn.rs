//! # MountainComposition::Fact::Constants::Fn: Render the generated module from the typed store rows.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/Constants.rs` from the typed
//!   `Store::Upstream::Constant` rows of `At` (`Target/Knowledge.redb`) as
//!   `quote!` tokens printed through `Hosted::Code::Pretty`.
//! - `MUST` sort the parsed rows by `Name` then `Origin` before selecting, so a
//!   duplicated symbol resolves to the same row, and emit the managed-settings
//!   basename const after the selected consts.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitConstants` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

/// Render the generated module from the typed store rows.
///
/// # Errors
///
/// Returns a message naming the store when the rows cannot be read, or
/// naming a selected symbol that the fact does not carry.
pub(crate) fn Fn(At: &Path) -> Result<String, String> {
	let Typed = Store::Upstream::Constant::Read(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let mut Parsed: Vec<Store::Upstream::Constant::Type> = Typed
		.into_iter()
		.map(|Each| {
			Store::Upstream::Constant::Type {
				Name: Each.Name,

				Value: Each.Value,

				Family: Each.Family,

				Origin: Each.Origin,
			}
		})
		.collect();

	// Rest merges per-file scans in walk order; sort so a duplicated symbol
	// (e.g. FOLDER_SETTINGS_PATH in configuration.ts and preferences.ts)
	// always resolves to the same row.
	Parsed.sort_by(|A, B| A.Name.cmp(&B.Name).then(A.Origin.cmp(&B.Origin)));

	let mut Items: Vec<TokenStream> = Vec::new();

	for (Symbol, Name) in Selected {
		let Row = Find(&Parsed, Symbol, At)?;

		let mut Doc = String::new();

		let _ =
			write!(Doc, " `{Symbol}` from `{}` ({}).", Row.Family, Row.Origin);

		let Name = format_ident!("{}", Name);

		let Value = Row.Value.as_str();

		Items.push(quote! {
			#[doc = #Doc]
			pub const #Name: &str = #Value;
		});
	}

	let PathRow = Find(&Parsed, ManagedSettingsPathSymbol, At)?;

	let FileName =
		PathRow.Value.rsplit(['/', '\\']).next().unwrap_or(&PathRow.Value);

	let mut Doc = String::new();

	let _ = write!(
		Doc,
		" Basename of `{ManagedSettingsPathSymbol}` ({}).",
		PathRow.Origin
	);

	let Name = format_ident!("{}", ManagedSettingsFileNameConst);

	Items.push(quote! {
		#[doc = #Doc]
		pub const #Name: &str = #FileName;
	});

	Ok(Hosted::Code::Pretty::Fn(
		quote! { #(#Items)* },
		"// # Surface::Constants: upstream constants derived from the Rest `constants` fact\n\
		 //\n\
		 // ## Contract\n\
		 //\n\
		 // - One `pub const` per selected upstream constant, named by the selected mapping and documented with its family and source origin.\n\
		 // - The managed-settings basename constant is emitted after the selected constants.\n\
		 // - `MUST NOT` be edited by hand: `Maintain Build Mountain` rewrites the file from Rest's `constants` fact.\n\
		 //\n\
		 // ## Limits\n\
		 //\n\
		 // - Only as current as the last build; an unreadable store or a selected symbol the fact does not carry fails the build.\n"
	))
}

use std::{fmt::Write as _, path::Path};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::Fact::Constants::{
	Find::Fn as Find,
	ManagedSettingsFileNameConst::Const as ManagedSettingsFileNameConst,
	ManagedSettingsPathSymbol::Const as ManagedSettingsPathSymbol,
	Selected::Const as Selected,
};

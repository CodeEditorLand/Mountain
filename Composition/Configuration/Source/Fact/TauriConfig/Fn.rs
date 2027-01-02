//! # MountainComposition::Fact::TauriConfig::Fn: Render the generated module from the typed store rows.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/TauriConfig.rs` from the typed
//!   `Store::Upstream::TauriConfig` rows of `At` (`Target/Knowledge.redb`) as
//!   `quote!` tokens printed through `Hosted::Code::Pretty`.
//! - `MUST` sort the parsed rows by `Key` then `Origin` before selecting, emit
//!   the selected string rows in declaration order, and refuse a selected key
//!   whose kind is not `string`.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitTauriConfig` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

/// Render the generated module from the typed store rows.
///
/// # Errors
///
/// Returns a message naming the store when the rows cannot be read, or
/// naming a selected key that the fact does not carry or that is not a
/// string.
pub(crate) fn Fn(At: &Path) -> Result<String, String> {
	let Typed = Store::Upstream::TauriConfig::Read(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let mut Parsed: Vec<Common::TauriConfig::Row::Row> = Typed
		.into_iter()
		.map(|Each| {
			Common::TauriConfig::Row::Row {
				Key: Each.Key,

				Value: Each.Value,

				Kind: Each.Kind,

				Origin: Each.Origin,
			}
		})
		.collect();

	// Rest walks the config in document order; sort so a duplicated key
	// always resolves to the same row.
	Parsed.sort_by(|A, B| A.Key.cmp(&B.Key).then(A.Origin.cmp(&B.Origin)));

	let mut Items: Vec<TokenStream> = Vec::new();

	for (Key, Name) in Selected {
		let Row = Find(&Parsed, Key, At)?;

		if Row.Kind != "string" {
			let mut Message = String::new();

			let _ = write!(
				Message,
				"{}: {Key} is {} not string",
				At.display(),
				Row.Kind
			);

			return Err(Message);
		}

		let mut Doc = String::new();

		let _ = write!(Doc, " `{Key}` ({}).", Row.Origin);

		let Name = format_ident!("{}", Name);

		let Value = Row.Value.as_str();

		Items.push(quote! {
			#[doc = #Doc]
			pub const #Name: &str = #Value;
		});
	}

	Ok(Hosted::Code::Pretty::Fn(
		quote! { #(#Items)* },
		"// # Surface::TauriConfig: Tauri configuration values derived from the Rest `tauriConfig` fact\n\
		 //\n\
		 // ## Contract\n\
		 //\n\
		 // - One `&str` `pub const` per selected string key, in declaration order, documented with its origin.\n\
		 // - `MUST NOT` be edited by hand: `Maintain Build Mountain` rewrites the file from Rest's `tauriConfig` fact.\n\
		 //\n\
		 // ## Limits\n\
		 //\n\
		 // - Only as current as the last build; an unreadable store, a missing selected key or a selected key whose kind is not `string` fails the build.\n"
	))
}

use std::{fmt::Write as _, path::Path};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::Fact::TauriConfig::{Find::Fn as Find, Selected::Const as Selected};

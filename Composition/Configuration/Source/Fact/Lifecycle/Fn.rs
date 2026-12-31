//! # MountainComposition::Fact::Lifecycle::Fn: Render the generated module from the typed store rows.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/Lifecycle.rs` from the typed
//!   `Store::Upstream::LifecyclePhase` rows of `At` (`Target/Knowledge.redb`)
//!   as `quote!` tokens printed through `Hosted::Code::Pretty`.
//! - `MUST` emit the selected phases in declaration order as `u8` consts and
//!   refuse a value that does not fit `u8`.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitLifecycle` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

/// Render the generated module from the typed store rows.
///
/// # Errors
///
/// Returns a message naming the store when the rows cannot be read, or
/// naming a selected symbol that the fact does not carry or a value that does
/// not fit `u8`.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Typed = Store::Upstream::LifecyclePhase::Read(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let Parsed:Vec<Common::LifecyclePhase::Row::Row> = Typed
		.into_iter()
		.map(|Each| {
			Common::LifecyclePhase::Row::Row {
				Name:Each.Name,

				Value:Each.Value,

				Origin:Each.Origin,
			}
		})
		.collect();

	let mut Items:Vec<TokenStream> = Vec::new();

	for Name in Selected {
		let Row = Find(&Parsed, Name, At)?;

		let Value = u8::try_from(Row.Value).map_err(|_| {
			let mut Message = String::new();

			let _ = write!(
				Message,
				"{}: {Name} value {} does not fit u8",
				At.display(),
				Row.Value
			);

			Message
		})?;

		let mut Doc = String::new();

		let _ = write!(Doc, " `{Name}` from `{}`.", Row.Origin);

		let Name = format_ident!("{}", Name);

		let Number = Literal::u8_unsuffixed(Value);

		Items.push(quote! {
			#[doc = #Doc]
			pub const #Name: u8 = #Number;
		});
	}

	Ok(Hosted::Code::Pretty::Fn(
		quote! { #(#Items)* },
		"// Upstream lifecycle phases derived by Maintain Build Mountain from \
		 Rest's\n// lifecyclePhase fact.\n",
	))
}

use std::{
	fmt::Write as _,
	path::{Path, PathBuf},
};

use Compositional::Build::Build::BuildBuild as Build;
use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

use crate::{
	Fact::Lifecycle::{
		EmitLifecycle::Fn as EmitLifecycle,
		Facts::Const as Facts,
		File::Const as File,
		Find::Fn as Find,
		Selected::Const as Selected,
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

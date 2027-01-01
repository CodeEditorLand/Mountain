//! # Lowering::Type::Named: the Rust type one projected type names, resolving the selected type itself.

/// The Rust type one projected type names, resolving the selected type itself.
///
/// A projection names its own type in parameter and return positions, and that
/// name is not in the primitive table: it is the struct being emitted.
pub(crate) fn Fn(Type: &str, Context: &Context<'_>) -> Result<Token, String> {
	match Type.strip_prefix("Option:") {
		Some(Inner) => {
			let Inner = Fn(Inner, Context)?;

			return Ok(quote!(core::option::Option<#Inner>));
		},

		None => {},
	}

	match Context.Known.iter().any(|Each| Each.Name == Type) {
		true => {
			let Ident = Ident::new(Type, Span::call_site());

			Ok(quote!(#Ident))
		},

		false => Rust(Type),
	}
}

use proc_macro2::{Ident, Span, TokenStream as Token};
use quote::quote;

use super::{
	super::Contract::Context::ContractContextRow as Context,
	Rust::Fn as Rust,
};

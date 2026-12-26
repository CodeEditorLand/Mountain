//! # Lowering::Type::Rust: the Rust type one projected type names.

/// The Rust type one projected type names.
pub(crate) fn Fn(Type:&str) -> Result<Token, String> {

	match Type.strip_prefix("Option:") {
		Some(Inner) => {
			let Inner = Fn(Inner)?;

			return Ok(quote!(::core::option::Option<#Inner>));
		},

		None => {},
	}

	// A container recurses into its element, so `Vec<U32>` is `Vec<u32>` and
	// `Vec<Position>` is `Vec<Position>`. Spelling the container here rather
	// than at every call site is what lets the producer name one without
	// knowing the consumer's path to `Vec`.
	match Type.strip_prefix("Vec<").and_then(|Each| Each.strip_suffix('>')) {
		Some(Inner) => {
			let Inner = Fn(Inner)?;

			return Ok(quote!(::std::vec::Vec<#Inner>));
		},

		None => {},
	}

	// A callback is a value, so it is boxed: `Box<dyn Fn(..) -> ..>` covers
	// storing, returning and calling it later, which `impl Fn` would reject.
	match Type.strip_prefix("Fn~") {
		Some(Rest) => {
			let (Argument, Return) =
				M!(Take_Some_Or(Rest.rsplit_once('~'), Pair, {
					return Err(format!(
						"`{Type}` is not a closure spelling: expected \
						 `Fn~args~result`"
					));
				}));

			let mut Spelled = Token::new();

			for Each in Argument.split(',').filter(|Each| !Each.is_empty()) {
				let Each = Fn(Each)?;

				Spelled.extend(quote!(#Each,));
			}

			let Return = Fn(Return)?;

			return Ok(quote!(
				::std::boxed::Box<dyn ::core::ops::Fn(#Spelled) -> #Return>
			));
		},

		None => {},
	}

	match Type {
		"U32" => Ok(quote!(u32)),

		"I32" => Ok(quote!(i32)),

		"Boolean" => Ok(quote!(bool)),

		"String" => Ok(quote!(String)),

		"Unit" => Ok(quote!(())),

		Other => {
			Err(format!(
				"type `{Other}` has no lowering: the consumer will not guess \
				 one"
			))
		},
	}
}

use proc_macro2::{Ident, Span, TokenStream as Token};

use quote::quote;

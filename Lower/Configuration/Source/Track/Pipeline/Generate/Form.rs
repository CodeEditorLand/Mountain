//! # Track::Pipeline::Generate::Form: one predicate as a Rust value.

use proc_macro2::TokenStream as Token;
use quote::quote;
use crate::Track::Predicate::Enum::Type as Predicate;

/// One predicate as a Rust value.
pub(crate) fn Fn(Value:&Predicate) -> Token {
	let Path = quote! { crate::Track::Predicate::Enum };

	match Value {
		Predicate::Exact(Text) => {
			quote! { #Path::Exact(String::from(#Text)) }
		},

		Predicate::Prefix(Text) => {
			quote! { #Path::Prefix(String::from(#Text)) }
		},

		Predicate::Suffix(Text) => {
			quote! { #Path::Suffix(String::from(#Text)) }
		},

		Predicate::All(Each) => {
			let Each = Each.iter().map(Form);

			quote! { #Path::All(vec![#(#Each),*]) }
		},

		Predicate::Any(Each) => {
			let Each = Each.iter().map(Form);

			quote! { #Path::Any(vec![#(#Each),*]) }
		},

		Predicate::Not(One) => {
			let One = Form(One);

			quote! { #Path::Not(Box::new(#One)) }
		},

		Predicate::Unsupported(Text) => {
			quote! { #Path::Unsupported(String::from(#Text)) }
		},
	}
}

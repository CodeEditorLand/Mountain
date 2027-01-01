//! # Track::Pipeline::Generate::Form: one predicate as a Rust value.

/// One predicate as a compact Rust value expression token tree.
pub(crate) fn Fn(Value: &Predicate) -> TokenStream {
	match Value {
		Predicate::Exact(Text) => {
			quote! { crate::Track::Predicate::Enum::Exact(String::from(#Text)) }
		},

		Predicate::Prefix(Text) => {
			quote! { crate::Track::Predicate::Enum::Prefix(String::from(#Text)) }
		},

		Predicate::Suffix(Text) => {
			quote! { crate::Track::Predicate::Enum::Suffix(String::from(#Text)) }
		},

		Predicate::All(Each) => {
			let Each: Vec<TokenStream> = Each.iter().map(Fn).collect();

			quote! { crate::Track::Predicate::Enum::All(vec![#(#Each),*]) }
		},

		Predicate::Any(Each) => {
			let Each: Vec<TokenStream> = Each.iter().map(Fn).collect();

			quote! { crate::Track::Predicate::Enum::Any(vec![#(#Each),*]) }
		},

		Predicate::Not(One) => {
			let One = Fn(One);

			quote! { crate::Track::Predicate::Enum::Not(Box::new(#One)) }
		},

		Predicate::Unsupported(Text) => {
			quote! { crate::Track::Predicate::Enum::Unsupported(String::from(#Text)) }
		},
	}
}

use proc_macro2::TokenStream;
use quote::quote;

use crate::Track::Predicate::Enum::TrackPredicateType as Predicate;

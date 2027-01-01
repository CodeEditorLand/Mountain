//! # Lowering::Type::Spell: spell one type, allowing the operation's own generic parameters.

/// Spell one type, allowing the operation's own generic parameters.
///
/// A type parameter is a name the source declared and the consumer emitted, so
/// it is spelled as an identifier rather than looked up. `Rust` refuses an
/// unknown name precisely so that this one case has to be written down instead
/// of happening by accident.
pub(crate) fn Fn(
	Type: &str,

	Parameter: &BBTreeSet<String>,

	Context: &Context<'_>,
) -> Result<Token, String> {
	match Parameter.contains(Type) {
		true => {
			let Name = Ident::new(Type, Span::call_site());

			Ok(quote!(#Name))
		},

		false => {
			// A container of a parameter is still a container: `Vec<T>` must
			// recurse here, not through `Rust`, or the element loses the
			// parameter it was spelled with.
			match Type
				.strip_prefix("Vec<")
				.and_then(|Each| Each.strip_suffix('>'))
			{
				Some(Inner) => {
					let Inner = Fn(Inner, Parameter, Context)?;

					return Ok(quote!(std::vec::Vec<#Inner>));
				},

				None => {},
			}

			match Type.strip_prefix("Option:") {
				Some(Inner) => {
					let Inner = Fn(Inner, Parameter, Context)?;

					return Ok(quote!(core::option::Option<#Inner>));
				},

				None => {},
			}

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

					for Each in
						Argument.split(',').filter(|Each| !Each.is_empty())
					{
						let Each = Fn(Each, Parameter, Context)?;

						Spelled.extend(quote!(#Each,));
					}

					let Return = Fn(Return, Parameter, Context)?;

					return Ok(quote!(
						std::boxed::Box<dyn core::ops::Fn(#Spelled) -> #Return>
					));
				},

				None => {},
			}

			Named(Type, Context)
		},
	}
}

use bbtree::unsync::BBTreeSet;
use proc_macro2::{Ident, Span, TokenStream as Token};
use quote::quote;

use super::{
	super::Contract::Context::ContractContextRow as Context,
	Named::Fn as Named,
};

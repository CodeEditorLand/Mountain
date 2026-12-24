//! # Lowering::Operation::Default: lower the all-defaults companion, when every parameter has a default.

use proc_macro2::{Ident, Span, TokenStream as Token};
use quote::quote;
use crate::Model::Operation::Kind::Enum as Kind;
use crate::Model::Operation::Operation::Struct as Operation;
use super::super::Contract::Context::Struct as Context;
use super::super::Statement::Value::Fn as Value_;
use super::super::Type::Named::Fn as Named;
use super::super::Type::Snake::Fn as Snake;

/// Lower the all-defaults companion, when every parameter has a default.
///
/// Rust has no default arguments, so the faithful projection is the full-arity
/// function plus one companion that supplies every default at once. A partial
/// default set has no representable call, and this lowering refuses it.
pub(crate) fn Fn(
	Operation:&Operation,
	Name:&Ident,
	Context:&Context<'_>,
) -> Result<Token, String> {
	match (
		Operation.Parameter.iter().any(|Each| Each.Default.is_some()),
		Operation.Parameter.iter().all(|Each| Each.Default.is_some()),
	) {
		(false, _) => return Ok(Token::new()),

		(true, false) => {
			return Err(format!(
				"`{}` declares some but not all parameter defaults: the \
				 consumer cannot express a partial default call",
				Operation.Name
			));
		},

		(true, true) => {},
	}

	let Return = Named(&Operation.Return, Context)?;

	let Companion = Ident::new(
		&format!("{}_default", Snake(&Operation.Name)),
		Span::call_site(),
	);

	let mut Argument = Token::new();

	for Each in &Operation.Parameter {
		let Value = match &Each.Default {
			Some(Value) => Value_(Value, Context)?,

			None => {
				return Err(format!(
					"`{}` has a parameter with no default in a default set",
					Operation.Name
				));
			},
		};

		Argument.extend(quote! { #Value, });
	}

	match Operation.Kind {
		Kind::Instance => {
			Ok(quote! {
				/// The upstream defaults, applied in one call.
				pub fn #Companion(&self) -> #Return {
					self.#Name(#Argument)
				}
			})
		},

		Kind::Static => {
			Ok(quote! {
				/// The upstream defaults, applied in one call.
				pub fn #Companion() -> #Return {
					#Name(#Argument)
				}
			})
		},
	}
}

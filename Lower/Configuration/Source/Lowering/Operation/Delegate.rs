//! # Lowering::Operation::Delegate: lower one inherited instance operation as a forwarding function.

/// Lower one inherited instance operation as a forwarding function.
///
/// The base value is built from the flattened fields, so this wrapper is the
/// only code that knows the inheritance existed. Statics need no wrapper: they
/// are already free functions in the consumer's scope.
pub(crate) fn Fn(
	Operation:&Operation,
	Base:&str,
	Context:&Context<'_>,
) -> Result<Token, String> {
	let Name = Ident::new(&Snake(&Operation.Name), Span::call_site());

	let Return = Named(&Operation.Return, Context)?;

	let Field = Context
		.Known
		.iter()
		.find(|Each| Each.Name == Base)
		.map(|Each| Each.Field.as_slice())
		.ok_or_else(|| {
			format!(
				"`{}` delegates to `{Base}`, which the projection does not \
				 carry",
				Operation.Name
			)
		})?;

	let BaseName = Ident::new(Base, Span::call_site());

	let mut Init = Token::new();

	for Each in Field {
		let FieldName = Ident::new(&Snake(&Each.Name), Span::call_site());

		Init.extend(quote! { #FieldName:self.#FieldName, });
	}

	let mut Parameter = Token::new();

	let mut Argument = Token::new();

	for Each in &Operation.Parameter {
		let ParameterName = Ident::new(&Snake(&Each.Name), Span::call_site());

		// The base's own instance methods take their receiver as a borrow, so
		// a parameter typed as the base keeps that spelling here. Everything
		// else is by value, matching `Operation_`.
		let ParameterType = match Each.Type == Base {
			true => {
				let Spelled = Ident::new(Base, Span::call_site());

				quote!(&#Spelled)
			},

			false => Named(&Each.Type, Context)?,
		};

		Parameter.extend(quote! { #ParameterName:#ParameterType, });

		Argument.extend(quote! { #ParameterName, });
	}

	Ok(quote! {
		/// Inherited from the base type, by delegation.
		pub fn #Name(&self, #Parameter) -> #Return {
			#BaseName { #Init }.#Name(#Argument)
		}
	})
}

use proc_macro2::{Ident, Span, TokenStream as Token};
use quote::quote;
use crate::Model::Operation::Operation::Struct as Operation;
use super::super::Contract::Context::Struct as Context;
use super::super::Type::Named::Fn as Named;
use super::super::Type::Snake::Fn as Snake;

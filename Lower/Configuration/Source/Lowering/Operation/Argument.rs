//! # Lowering::Operation::Argument: lower a call's arguments, comma-separated and ready to interpolate.

use proc_macro2::TokenStream as Token;
use quote::quote;
use crate::Model::Expression::Expression::Enum as Expression;
use super::super::Contract::Context::Struct as Context;
use super::super::Statement::Value::Fn as Value_;

/// Lower a call's arguments, comma-separated and ready to interpolate.
pub(crate) fn Fn(
	Argument:&[Expression],
	Context:&Context<'_>,
) -> Result<Token, String> {
	let mut Out = Token::new();

	for Each in Argument {
		let Value = Value_(Each, Context)?;

		Out.extend(quote! { #Value, });
	}

	Ok(Out)
}

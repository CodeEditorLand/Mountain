//! # Lowering::Statement::Step: lower one instruction.

/// Lower one instruction.
pub(crate) fn Fn(
	Instruction:&Instruction,

	Context:&Context<'_>,
) -> Result<Token, String> {

	match Instruction {
		// `return this;` in TypeScript returns the receiver itself. Rust's
		// receiver is a borrow, so the value is cloned rather than moved out
		// of it; the projection always derives `Clone`.
		Instruction::Return { Value: Expression::This } => {
			Ok(quote! { return self.clone(); })
		},

		Instruction::Return { Value } => {
			let Value = Value_(Value, Context)?;

			Ok(quote! { return #Value; })
		},

		Instruction::Let { Name, Value, Mutable } => {
			let Name = Ident::new(&Snake(Name), Span::call_site());

			let Value = Value_(Value, Context)?;

			let Mutable = match Mutable {
				true => quote!(mut),

				false => Token::new(),
			};

			Ok(quote! { let #Mutable #Name = #Value; })
		},

		Instruction::Declare { Name, Type } => {
			let Name = Ident::new(&Snake(Name), Span::call_site());

			let Type = Named(Type, Context)?;

			Ok(quote! { let mut #Name:#Type; })
		},

		Instruction::Assign { Name, Value } => {
			let Name = Ident::new(&Snake(Name), Span::call_site());

			let Value = Value_(Value, Context)?;

			Ok(quote! { #Name = #Value; })
		},

		Instruction::Push { Target, Value } => {
			let Target = Value_(Target, Context)?;

			let Value = Value_(Value, Context)?;

			Ok(quote! { (#Target).push(#Value); })
		},

		Instruction::While { Condition, Body } => {
			let Condition = Value_(Condition, Context)?;

			let mut Step = Token::new();

			for Each in Body {
				Step.extend(Fn(Each, Context)?);
			}

			Ok(quote! {
				while #Condition {
					#Step
				}
			})
		},

		Instruction::If { Condition, Then, Otherwise } => {
			let Condition = Value_(Condition, Context)?;

			let mut Then_ = Token::new();

			for Each in Then {
				Then_.extend(Fn(Each, Context)?);
			}

			let mut Otherwise_ = Token::new();

			for Each in Otherwise {
				Otherwise_.extend(Fn(Each, Context)?);
			}

			match Otherwise.is_empty() {
				true => {
					Ok(quote! {
						if #Condition {
							#Then_
						}
					})
				},

				false => {
					Ok(quote! {
						if #Condition {
							#Then_
						} else {
							#Otherwise_
						}
					})
				},
			}
		},
	}
}

use proc_macro2::{Ident, Span, TokenStream as Token};

use quote::quote;

use crate::Model::{
	Expression::Expression::ExpressionExpression as Expression,
	Operation::Instruction::OperationInstruction as Instruction,
};

use super::{
	super::{
		Contract::Context::ContractContextRow as Context,
		Type::{Named::Fn as Named, Snake::Fn as Snake},
	},
	Value::Fn as Value_,
};

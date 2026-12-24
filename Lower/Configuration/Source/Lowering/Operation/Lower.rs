//! # Lowering::Operation::Lower: lower one realised member.

use bbtree::unsync::BBTreeSet;
use proc_macro2::{Ident, Span, TokenStream as Token};
use quote::quote;
use crate::Model::Operation::Instruction::Enum as Instruction;
use crate::Model::Operation::Kind::Enum as Kind;
use crate::Model::Operation::Operation::Struct as Operation;
use super::Name::Fn as Operation_Name;
use super::Default::Fn as Default_;
use super::super::Contract::Context::Struct as Context;
use super::super::Statement::Step::Fn as Step_;
use super::super::Type::Spell::Fn as Spell;
use super::super::Type::Snake::Fn as Snake;

/// Lower one realised member.
pub(crate) fn Fn(
	Operation:&Operation,
	Body:&[Instruction],
	Owner:&Ident,
	Context:&Context<'_>,
) -> Result<Token, String> {
	let Spelled = Owner.to_string();

	let Name = Ident::new(
		&Operation_Name(Operation, &Spelled, Context),
		Span::call_site(),
	);

	// A type parameter is a name the source declared and the consumer emits. It
	// is spelled as an identifier rather than looked up, because `Rust` refuses
	// an unknown name precisely so that this one case is explicit.
	let Generic:BBTreeSet<String> =
		Operation.TypeParameter.iter().cloned().collect();

	let Generics = match Generic.is_empty() {
		true => Token::new(),

		false => {
			let mut Each = Token::new();

			for One in &Operation.TypeParameter {
				let Name = Ident::new(One, Span::call_site());

				Each.extend(quote! { #Name, });
			}

			quote!(<#Each>)
		},
	};

	let Return = Spell(&Operation.Return, &Generic, Context)?;

	let Receiver = match Operation.Kind {
		Kind::Static => {
			let Type = Ident::new(&Spelled, Span::call_site());

			quote!(&#Type)
		},

		Kind::Instance => quote!(&Self),
	};

	let mut Parameter = Token::new();

	for Each in &Operation.Parameter {
		let ParameterName = Ident::new(&Snake(&Each.Name), Span::call_site());

		let ParameterType = match Each.Type == Spelled {
			true => Receiver.clone(),

			false => {
				let Type = Spell(&Each.Type, &Generic, Context)?;

				quote!(#Type)
			},
		};

		let Mutable = match Each.Mutable {
			true => quote!(mut),

			false => Token::new(),
		};

		Parameter.extend(quote! { #Mutable #ParameterName:#ParameterType, });
	}

	let mut Step = Token::new();

	for Each in Body {
		Step.extend(Step_(Each, Context)?);
	}

	let Main = match Operation.Kind {
		Kind::Static => {
			quote! {
				pub fn #Name #Generics (#Parameter) -> #Return {
					#Step
				}
			}
		},

		Kind::Instance => {
			quote! {
				pub fn #Name #Generics (&self, #Parameter) -> #Return {
					#Step
				}
			}
		},
	};

	let Default = Default_(Operation, &Name, Context)?;

	Ok(quote! {
		#Main
		#Default
	})
}

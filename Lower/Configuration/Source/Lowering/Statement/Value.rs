//! # Lowering::Statement::Value: lower one expression.

/// Lower one expression.
pub(crate) fn Fn(
	Expression:&Expression,
	Context:&Context<'_>,
) -> Result<Token, String> {
	match Expression {
		Expression::Member { Target, Name } => {
			let Target = Fn(Target, Context)?;

			let Name = Ident::new(&Snake(Name), Span::call_site());

			Ok(quote!(#Target.#Name))
		},

		Expression::Local { Name } => {
			let Name = Ident::new(&Snake(Name), Span::call_site());

			Ok(quote!(#Name))
		},

		Expression::This => Ok(quote!(self)),

		Expression::Boolean { Value } => Ok(quote!(#Value)),

		Expression::Null => Ok(quote!(::core::option::Option::None)),

		Expression::Number { Value } => {
			let Literal = proc_macro2::Literal::i64_unsuffixed(*Value);

			Ok(quote!(#Literal))
		},

		Expression::Text { Value } => {
			let Literal = proc_macro2::Literal::string(Value);

			Ok(quote!(#Literal))
		},

		Expression::Concat { Left, Right } => {
			let Left = Fn(Left, Context)?;

			let Right = Fn(Right, Context)?;

			Ok(quote!(::std::format!("{}{}", #Left, #Right)))
		},

		Expression::Record { Field } => {
			let Spelled = Ident::new(Context.Owner, Span::call_site());

			let mut Init = Token::new();

			for Each in Context.Field {
				let Named = Field
					.iter()
					.find(|One| One.Name == Each.Name)
					.ok_or_else(|| {
						format!(
							"the record literal has no field `{}`",
							Each.Name
						)
					})?;

				let Name = Ident::new(&Snake(&Each.Name), Span::call_site());

				let Value = Fn(&Named.Value, Context)?;

				Init.extend(quote! { #Name:#Value, });
			}

			Ok(quote!(#Spelled { #Init }))
		},

		Expression::Arithmetic { Operator, Left, Right } => {
			let Left = Fn(Left, Context)?;

			let Right = Fn(Right, Context)?;

			match Operator {
				Arithmetic::Add => Ok(quote!((#Left + #Right))),

				Arithmetic::Subtract => Ok(quote!((#Left - #Right))),

				Arithmetic::Multiply => Ok(quote!((#Left * #Right))),

				Arithmetic::SaturatingAdd => {
					Ok(quote!((#Left).saturating_add(#Right)))
				},

				Arithmetic::SaturatingSubtract => {
					Ok(quote!((#Left).saturating_sub(#Right)))
				},
			}
		},

		Expression::Int32Coerce { Value } => {
			let Value = Fn(Value, Context)?;

			Ok(quote!((#Value as i32)))
		},

		Expression::Not { Value } => {
			let Value = Fn(Value, Context)?;

			Ok(quote!(!(#Value)))
		},

		Expression::IsNone { Value } => {
			let Value = Fn(Value, Context)?;

			Ok(quote!((#Value).is_none()))
		},

		Expression::Some { Value } => {
			let Value = Fn(Value, Context)?;

			// Promotion clones: the argument may be a borrowed parameter or the
			// receiver, and the callee declared an owned optional. Every
			// projected type derives `Clone`, and a scalar clone is free.
			Ok(quote!(::core::option::Option::Some((#Value).clone())))
		},

		Expression::Length { Target } => {
			let Target = Fn(Target, Context)?;

			// The container's own operation, not a field: `length` on an array
			// is its element count on both sides, so no bound and no copy.
			Ok(quote!((#Target).len()))
		},

		Expression::Invoke { Callee, Argument } => {
			let Callee = Fn(Callee, Context)?;

			let mut Spelled = Token::new();

			for Each in Argument {
				let Each = Fn(Each, Context)?;

				Spelled.extend(quote!(#Each,));
			}

			Ok(quote!((#Callee)(#Spelled)))
		},

		Expression::Narrowed { Value, Name } => {
			let Value = Fn(Value, Context)?;

			let Name = Ident::new(&Snake(Name), Span::call_site());

			// The source's own short-circuit guards the projection: this is
			// only emitted after an `is_none()` test on the same value in the
			// same `&&` chain. Fall back to the field default if that
			// invariant ever stops holding.
			Ok(quote!(match (#Value).as_ref() {
				Some(Value) => Value.#Name,
				None => Default::default(),
			}))
		},

		Expression::Compare { Operator, Left, Right } => {
			let Left = Fn(Left, Context)?;

			let Right = Fn(Right, Context)?;

			let Operator = match Operator {
				Comparison::LessThan => quote!(<),

				Comparison::LessThanOrEqual => quote!(<=),

				Comparison::GreaterThan => quote!(>),

				Comparison::GreaterThanOrEqual => quote!(>=),

				Comparison::StrictEqual | Comparison::Equal => quote!(==),

				Comparison::StrictNotEqual | Comparison::NotEqual => quote!(!=),
			};

			Ok(quote!((#Left #Operator #Right)))
		},

		Expression::Logic { Operator, Left, Right } => {
			let Left = Fn(Left, Context)?;

			let Right = Fn(Right, Context)?;

			let Operator = match Operator {
				Logic::And => quote!(&&),

				Logic::Or => quote!(||),
			};

			Ok(quote!((#Left #Operator #Right)))
		},

		Expression::Call { Target, Method, Argument } => {
			let _Target = Ident::new(Target, Span::call_site());

			let Name = Snake(Method);

			// The same qualification the declaration used: a colliding static
			// is reachable only under its type-qualified name.
			let Name = match Context.Collide.contains(&Name) {
				true => format!("{}_{Name}", Snake(Target)),

				false => Name,
			};

			let Method = Ident::new(&Name, Span::call_site());

			let Argument = Argument_(Argument, Context)?;

			Ok(quote!(#Method(#Argument)))
		},

		Expression::Method { Name, Argument } => {
			let Name = Ident::new(&Snake(Name), Span::call_site());

			let Argument = Argument_(Argument, Context)?;

			Ok(quote!(self.#Name(#Argument)))
		},

		Expression::Intrinsic { Intrinsic, Argument } => {
			let Argument = Argument_(Argument, Context)?;

			match Intrinsic {
				Intrinsic::Max => Ok(quote!(::core::cmp::max(#Argument))),

				Intrinsic::Min => Ok(quote!(::core::cmp::min(#Argument))),
			}
		},

		Expression::Construct { Type, Argument } => {
			let Spelled = Ident::new(Type, Span::call_site());

			let Field = Context
				.Known
				.iter()
				.find(|Each| Each.Name == *Type)
				.map(|Each| Each.Field.as_slice())
				.ok_or_else(|| {
					format!(
						"`new {Type}(..)` names a type this projection did \
						 not carry"
					)
				})?;

			match Argument.len() == Field.len() {
				true => {},

				false => {
					return Err(format!(
						"`new {Type}(..)` passes {} arguments but the \
						 projection declares {} fields",
						Argument.len(),
						Field.len()
					));
				},
			}

			let mut Init = Token::new();

			for (Each, Value) in Field.iter().zip(Argument) {
				let FieldName =
					Ident::new(&Snake(&Each.Name), Span::call_site());

				let Value = Fn(Value, Context)?;

				Init.extend(quote! { #FieldName:#Value, });
			}

			Ok(quote!(#Spelled { #Init }))
		},
	}
}

use proc_macro2::{Ident, Span, TokenStream as Token};
use quote::quote;
use crate::Model::Expression::Arithmetic::Enum as Arithmetic;
use crate::Model::Expression::Comparison::Enum as Comparison;
use crate::Model::Expression::Expression::Enum as Expression;
use crate::Model::Expression::Intrinsic::Enum as Intrinsic;
use crate::Model::Expression::Logic::Enum as Logic;
use super::super::Contract::Context::Struct as Context;
use super::super::Operation::Argument::Fn as Argument_;
use super::super::Type::Snake::Fn as Snake;

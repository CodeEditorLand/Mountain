#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

//! # Macro: one projection into Rust tokens
//!
//! ## What this is
//!
//! The consumer's lowering. `Model!` takes one string literal holding a
//! `Land.BehaviouralIR/0` projection, refuses anything it has no lowering
//! for, and emits the struct, its realised operations, and the associated
//! `UNSUPPORTED` list naming the members the projection refused.
//!
//! ## Why it exists
//!
//! The macro never reads a file, never parses TypeScript and never names
//! OXC: it receives tokens and returns tokens. That is what keeps the
//! consumer's build closure free of `Maintain`, and it is why the same
//! macro expands both the upstream projection and the mutated one with no
//! change between them.
//!
//! ## What it refuses
//!
//! - A schema it does not read: the version is checked before anything is
//!   lowered, so a producer change is a loud failure and not a misparse.
//! - A type it cannot spell: a projection naming a type outside `U32`,
//!   `Boolean`, `String` and `Unit` fails the build rather than guessing.
//! - A member without a body: it is not emitted, and its name appears in
//!   `UNSUPPORTED` so the gap is visible in the generated API.
//!
//! ## Why the schema is declared twice
//!
//! `Maintain::Derive::Editor::Project` declares the writing side and this
//! file declares the reading side, on purpose. Depending on `Maintain`
//! would drag OXC into every consumer build, and `Common` - the only crate
//! both sides share - depends on Tauri, Tokio and Prometheus, which no
//! procedural macro should compile. A wire format's contract is its bytes;
//! two independent readers is what that means.

use proc_macro::TokenStream;
use proc_macro2::{Ident, Span, TokenStream as Token};
use quote::quote;
use serde::Deserialize;
use syn::{LitStr, parse_macro_input};

/// The one schema version this consumer reads.
const SCHEMA:&str = "Land.BehaviouralIR/0";

/// Expand one projection into a struct and its realised operations.
#[proc_macro]
pub fn Model(Input:TokenStream) -> TokenStream {
	let Literal = parse_macro_input!(Input as LitStr);

	match Expand(&Literal.value()) {
		Ok(Tokens) => Tokens.into(),

		Err(Reason) => {
			syn::Error::new(Literal.span(), Reason).to_compile_error().into()
		},
	}
}

/// Deserialise one projection and lower it.
fn Expand(Json:&str) -> Result<Token, String> {
	let Projection:Projection = serde_json::from_str(Json)
		.map_err(|Error| format!("projection is not valid JSON: {Error}"))?;

	match Projection.Schema.as_str() {
		SCHEMA => {},

		Other => {
			return Err(format!(
				"projection schema `{Other}` is not `{SCHEMA}`"
			));
		},
	}

	let mut Out = Token::new();

	for Each in &Projection.Module.Type {
		Out.extend(One(Each)?);
	}

	Ok(Out)
}

/// Lower one type.
fn One(Type:&Type) -> Result<Token, String> {
	let Name = Ident::new(&Type.Name, Span::call_site());

	let mut Field = Token::new();

	let mut Scalar = true;

	for Each in &Type.Field {
		let FieldName = Ident::new(&Snake(&Each.Name), Span::call_site());

		let FieldType = Rust(&Each.Type)?;

		match Each.Type.as_str() {
			"U32" | "Boolean" => {},

			_ => Scalar = false,
		}

		Field.extend(quote! { pub #FieldName:#FieldType, });
	}

	let Copy = match Scalar {
		true => quote!(Copy,),

		false => Token::new(),
	};

	let mut Method = Token::new();

	let mut Free = Token::new();

	let mut Unsupported:Vec<String> = Vec::new();

	for Each in &Type.Operation {
		let Body = match &Each.Body {
			Some(Body) => Body,

			None => {
				Unsupported.push(Snake(&Each.Name));

				continue;
			},
		};

		match Each.Kind {
			Kind::Static => Free.extend(Operation_(Each, Body, &Name)?),

			Kind::Instance => Method.extend(Operation_(Each, Body, &Name)?),
		}
	}

	Ok(quote! {
		#[derive(Debug, Clone, #Copy PartialEq, Eq, Hash)]
		pub struct #Name {
			#Field
		}

		impl #Name {
			#Method

			/// The members this projection refused, by their Rust name.
			///
			/// A refusal is part of the API: a reader can see which
			/// upstream behaviour has no native counterpart yet instead of
			/// assuming the generated type is complete.
			pub const UNSUPPORTED:&[&str] = &[#(#Unsupported),*];
		}

		#Free
	})
}

/// Lower one realised member.
fn Operation_(
	Operation:&Operation,
	Body:&[Instruction],
	Owner:&Ident,
) -> Result<Token, String> {
	let Name = Ident::new(&Snake(&Operation.Name), Span::call_site());

	let Return = Rust(&Operation.Return)?;

	let Owner = Owner.to_string();

	let Receiver = match Operation.Kind {
		Kind::Static => {
			let Spelled = Ident::new(&Owner, Span::call_site());

			quote!(&#Spelled)
		},

		Kind::Instance => quote!(&Self),
	};

	let mut Parameter = Token::new();

	for Each in &Operation.Parameter {
		let ParameterName = Ident::new(&Snake(&Each.Name), Span::call_site());

		let ParameterType = match Each.Type == Owner {
			true => Receiver.clone(),

			false => {
				let Spelled = Rust(&Each.Type)?;

				quote!(#Spelled)
			},
		};

		Parameter.extend(quote! { #ParameterName:#ParameterType, });
	}

	let mut Step = Token::new();

	for Each in Body {
		Step.extend(Step_(Each)?);
	}

	match Operation.Kind {
		Kind::Static => {
			Ok(quote! {
				pub fn #Name(#Parameter) -> #Return {
					#Step
				}
			})
		},

		Kind::Instance => {
			Ok(quote! {
				pub fn #Name(&self, #Parameter) -> #Return {
					#Step
				}
			})
		},
	}
}

/// Lower one instruction.
fn Step_(Instruction:&Instruction) -> Result<Token, String> {
	match Instruction {
		Instruction::Return { Value } => {
			let Value = Value_(Value)?;

			Ok(quote! { return #Value; })
		},

		Instruction::Let { Name, Value } => {
			let Name = Ident::new(&Snake(Name), Span::call_site());

			let Value = Value_(Value)?;

			Ok(quote! { let #Name = #Value; })
		},

		Instruction::If { Condition, Then, Otherwise } => {
			let Condition = Value_(Condition)?;

			let mut Then_ = Token::new();

			for Each in Then {
				Then_.extend(Step_(Each)?);
			}

			let mut Otherwise_ = Token::new();

			for Each in Otherwise {
				Otherwise_.extend(Step_(Each)?);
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

/// Lower one expression.
fn Value_(Expression:&Expression) -> Result<Token, String> {
	match Expression {
		Expression::Member { Target, Name } => {
			let Target = Value_(Target)?;

			let Name = Ident::new(&Snake(Name), Span::call_site());

			Ok(quote!(#Target.#Name))
		},

		Expression::Local { Name } => {
			let Name = Ident::new(&Snake(Name), Span::call_site());

			Ok(quote!(#Name))
		},

		Expression::This => Ok(quote!(self)),

		Expression::Boolean { Value } => Ok(quote!(#Value)),

		Expression::Number { Value } => {
			let Literal = proc_macro2::Literal::i64_unsuffixed(*Value);

			Ok(quote!(#Literal))
		},

		Expression::Arithmetic { Operator, Left, Right } => {
			let Left = Value_(Left)?;

			let Right = Value_(Right)?;

			let Operator = match Operator {
				Arithmetic::Subtract => quote!(-),

				Arithmetic::Multiply => quote!(*),
			};

			Ok(quote!((#Left #Operator #Right)))
		},

		Expression::Int32Coerce { Value } => {
			let Value = Value_(Value)?;

			Ok(quote!((#Value as i32)))
		},

		Expression::Compare { Operator, Left, Right } => {
			let Left = Value_(Left)?;

			let Right = Value_(Right)?;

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
			let Left = Value_(Left)?;

			let Right = Value_(Right)?;

			let Operator = match Operator {
				Logic::And => quote!(&&),

				Logic::Or => quote!(||),
			};

			Ok(quote!((#Left #Operator #Right)))
		},

		Expression::Call { Target, Method, Argument } => {
			let _Target = Ident::new(Target, Span::call_site());

			let Method = Ident::new(&Snake(Method), Span::call_site());

			let mut Argument_ = Token::new();

			for Each in Argument {
				let Value = Value_(Each)?;

				Argument_.extend(quote! { #Value, });
			}

			Ok(quote!(#Method(#Argument_)))
		},
	}
}

/// The Rust type one projected type names.
fn Rust(Type:&str) -> Result<Token, String> {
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

/// The consumer's spelling of one projected name.
///
/// The producer keeps the upstream spelling so a reader can find it in the
/// source; the conversion belongs here, once, rather than in every
/// projection.
fn Snake(Name:&str) -> String {
	let mut Out = String::with_capacity(Name.len() + 4);

	let mut Previous:Option<char> = None;

	for Each in Name.chars() {
		match Each.is_ascii_uppercase() {
			true => {
				match Previous {
					Some(Last) => {
						match Last.is_ascii_lowercase() || Last.is_ascii_digit()
						{
							true => Out.push('_'),

							false => {},
						}
					},

					None => {},
				}

				Out.push(Each.to_ascii_lowercase());
			},

			false => Out.push(Each),
		}

		Previous = Some(Each);
	}

	Out
}

// ===========================================================================
// The reading side of `Land.BehaviouralIR/0`.
//
// These mirror `Element/Maintain/Source/Derive/Editor/Project.rs`. Only the
// fields the lowering actually reads are declared, because serde ignores
// the rest: a producer that adds a field the consumer does not need costs
// this file nothing.
// ===========================================================================

/// One selected source module, as the consumer reads it.
#[derive(Deserialize)]
struct Projection {
	/// The schema the producer wrote.
	Schema:String,

	/// The selected types.
	Module:Module,
}

/// The types one projection selects.
#[derive(Deserialize)]
struct Module {
	/// The selected types, in source order.
	Type:Vec<Type>,
}

/// One type the consumer emits.
#[derive(Deserialize)]
struct Type {
	/// The type name.
	Name:String,

	/// The owned fields.
	Field:Vec<Field>,

	/// Every member, lowered or refused.
	Operation:Vec<Operation>,
}

/// One owned field.
#[derive(Deserialize)]
struct Field {
	/// The field name, in upstream spelling.
	Name:String,

	/// The projected type.
	Type:String,
}

/// One operation parameter.
#[derive(Deserialize)]
struct Parameter {
	/// The parameter name, in upstream spelling.
	Name:String,

	/// The projected type.
	Type:String,
}

/// Whether a member is reached through the type or an instance.
#[derive(Deserialize)]
enum Kind {
	/// Reached as `Type::name`.
	Static,

	/// Reached as `value.name()`.
	Instance,
}

/// One member of the selected type.
#[derive(Deserialize)]
struct Operation {
	/// The member name, in upstream spelling.
	Name:String,

	/// Whether the consumer emits an associated function or a method.
	Kind:Kind,

	/// The parameters.
	Parameter:Vec<Parameter>,

	/// The projected return type.
	Return:String,

	/// The lowered body, or `None` when `Unsupported` says why not.
	Body:Option<Vec<Instruction>>,

	/// Why this member was not lowered.
	Unsupported:Option<String>,
}

/// One lowered step of an operation body.
#[derive(Deserialize)]
#[serde(tag = "Kind")]
enum Instruction {
	/// Return one expression.
	Return {
		/// The returned expression.
		Value:Expression,
	},

	/// Bind one expression to a local name.
	Let {
		/// The bound name.
		Name:String,

		/// The bound value.
		Value:Expression,
	},

	/// Branch on one expression.
	If {
		/// The condition.
		Condition:Expression,

		/// The steps taken when it holds.
		Then:Vec<Instruction>,

		/// The steps taken when it does not.
		Otherwise:Vec<Instruction>,
	},
}

/// One lowered expression.
#[derive(Deserialize)]
#[serde(tag = "Kind")]
enum Expression {
	/// `target.name`
	Member {
		/// The value the field is read from.
		Target:Box<Expression>,

		/// The field name.
		Name:String,
	},

	/// One of this operation's parameters.
	Local {
		/// The parameter name.
		Name:String,
	},

	/// The receiver of an instance operation.
	This,

	/// A boolean constant.
	Boolean {
		/// The constant's value.
		Value:bool,
	},

	/// A numeric constant.
	Number {
		/// The constant's value.
		Value:i64,
	},

	/// Subtract or multiply two numbers.
	Arithmetic {
		/// Which operation.
		Operator:Arithmetic,

		/// The left operand.
		Left:Box<Expression>,

		/// The right operand.
		Right:Box<Expression>,
	},

	/// Coerce a number to a signed 32-bit integer.
	Int32Coerce {
		/// The coerced value.
		Value:Box<Expression>,
	},

	/// Compare two expressions.
	Compare {
		/// Which comparison.
		Operator:Comparison,

		/// The left operand.
		Left:Box<Expression>,

		/// The right operand.
		Right:Box<Expression>,
	},

	/// Combine two booleans.
	Logic {
		/// Which connective.
		Operator:Logic,

		/// The left operand.
		Left:Box<Expression>,

		/// The right operand.
		Right:Box<Expression>,
	},

	/// Invoke one realised operation of this projection.
	Call {
		/// The type that declares it.
		Target:String,

		/// The operation name.
		Method:String,

		/// The arguments.
		Argument:Vec<Expression>,
	},
}

/// An arithmetic operation the consumer has a lowering for.
#[derive(Deserialize)]
enum Arithmetic {
	/// `a - b`
	Subtract,

	/// `a * b`
	Multiply,
}

/// A comparison the consumer has a lowering for.
#[derive(Deserialize)]
enum Comparison {
	/// `a < b`
	LessThan,

	/// `a <= b`
	LessThanOrEqual,

	/// `a > b`
	GreaterThan,

	/// `a >= b`
	GreaterThanOrEqual,

	/// `a === b`
	StrictEqual,

	/// `a !== b`
	StrictNotEqual,

	/// `a == b`
	Equal,

	/// `a != b`
	NotEqual,
}

/// A boolean connective the consumer has a lowering for.
#[derive(Deserialize)]
enum Logic {
	/// `a && b`
	And,

	/// `a || b`
	Or,
}

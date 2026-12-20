//! # Lower: one projection into Rust tokens
//!
//! ## Contract
//!
//! - `Plan(<Text>) -> Result<String, String>`: parses `<Text>` as JSON,
//!   requires `Schema == SCHEMA`, and expands it through `Expand`.
//! - `Expand(<JSON>) -> Result<String, String>`: lowers the projection to
//!   tokens, parses them with `syn` and returns formatted Rust source.
//! - `MUST` reject a schema other than `Land.BehaviouralIR/0` before lowering
//!   anything.
//! - `MUST` record a member with no body in the generated `UNSUPPORTED` list
//!   instead of emitting it.
//! - Refuses invalid JSON, a foreign or missing schema, an unsupported type,
//!   partial parameter defaults, an unknown delegate base, a record literal
//!   missing a field, a constructor arity mismatch and malformed closure
//!   spellings (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - Does not read files, parse TypeScript or name OXC: it takes a string
//!   literal holding a projection and returns tokens.
//! - Lowers only `U32`, `I32`, `Boolean`, `String`, `Unit`, `Option:`,
//!   `Vec<...>` and `Fn~...~...`; any other type is a build error.
//! - Does not express partial default sets: all parameters must have a default
//!   or none may.
//! - Reads only the projection fields it declares; unknown JSON fields are
//!   ignored by serde.
//!
//! Because: the consumer build closure stays free of `Maintain` and OXC, and
//! the schema is declared on both sides because `Common` depends on Tauri,
//! Tokio and Prometheus.
//!
//! Crate root: declares `Template`, `Protocol`, `Track` and the test module
//! `TrackTest`; retains `SCHEMA`, `Context`, `Plan`, `Expand` and the private
//! lowering helpers in this file.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Template;

/// The parser tree and the dispatch.
pub mod CLI;

pub mod Protocol;

pub mod Track;

#[cfg(test)]
mod TrackTest;

use std::collections::BTreeSet;

use bbtree::unsync::BBTreeMap;
use proc_macro2::{Ident, Literal, Span, TokenStream as Token};
use quote::quote;
use serde::Deserialize;

/// The one schema version this consumer reads.
pub const SCHEMA:&str = "Land.BehaviouralIR/0";

/// What a lowering needs to know about the type being emitted.
struct Context<'a> {
	/// The selected type's name.
	Owner:&'a str,

	/// The selected type's fields, in projected order.
	Field:&'a [Field],

	/// Every type this projection carries, including dependencies.
	Known:&'a [Type],

	/// Static operation names declared by more than one carried type.
	///
	/// A static is emitted as a free function, so two types cannot both own
	/// `lift`. A colliding name is qualified by its type instead - only the
	/// colliding ones, so the ordinary API keeps its plain spelling.
	Collide:&'a BTreeSet<String>,
}

/// Validate one plan and expand it.
///
/// The schema check lives here rather than in a build script so a test can
/// exercise it: a build script cannot be unit-tested, and a stale plan is the
/// most likely reason a consumer fails. The build script keeps only the parts
/// that are genuinely about building - where the plan is and where the output
/// goes - and this keeps the part that is a decision.
///
/// # Errors
///
/// Returns a message when `<Text>` is not valid JSON, declares a schema other
/// than `SCHEMA`, or fails to expand.
pub fn Plan(Text:&str) -> Result<String, String> {
	let Parsed:serde_json::Value = serde_json::from_str(Text)
		.map_err(|Each| format!("the projection is not valid JSON: {Each}"))?;

	let Declared = M!(Parsed |> Key("Schema") |> Texted |> Or(""));

	match Declared == SCHEMA {
		true => Expand(Text),

		false => {
			Err(format!(
				"the plan declares schema `{Declared}`, not `{SCHEMA}`: \
				 re-run `Maintain Derive` to regenerate it"
			))
		},
	}
}

/// Expand one projection into ordinary Rust source.
///
/// This is a library function, not a proc macro. `Lower-Specialization` prefers
/// a generated function to a macro when the call shape is fixed, and the model
/// has exactly one call shape: the whole plan. A build script calls this once
/// and writes the result into `OUT_DIR`, so the plan is parsed once per build
/// rather than once per expansion, and the output is inspectable before rustc
/// sees it.
///
/// # Errors
///
/// Returns a message when the projection fails to lower or the generated
/// tokens are not valid Rust.
pub fn Expand(JSON:&str) -> Result<String, String> {
	let Tokens = Lower(JSON)?;

	// Formatting is not cosmetic here: the generated file is the artefact a
	// reader inspects and a reviewer diffs. Parsing it first also turns a
	// generation defect into one clear build message instead of a rustc error
	// pointing into a generated file.
	let File = syn::parse_file(&Tokens.to_string()).map_err(|Error| {
		format!("the generated model is not valid Rust: {Error}")
	})?;

	Ok(prettyplease::unparse(&File))
}

/// Deserialise one projection and lower it.
fn Lower(JSON:&str) -> Result<Token, String> {
	let Projection:Projection = serde_json::from_str(JSON)
		.map_err(|Error| format!("projection is not valid JSON: {Error}"))?;

	match Projection.Schema.as_str() {
		SCHEMA => {},

		Other => {
			return Err(format!(
				"projection schema `{Other}` is not `{SCHEMA}`"
			));
		},
	}

	let mut Seen:BBTreeMap<String, usize> = BBTreeMap::new();

	for Each in &Projection.Module.Type {
		for One in &Each.Operation {
			if matches!(One.Kind, Kind::Static) {
				*Seen.entry(Snake(&One.Name)).or_insert(0) += 1;
			}
		}
	}

	let Collide:BTreeSet<String> = Seen
		.into_iter()
		.filter(|(_, Count)| *Count > 1)
		.map(|(Name, _)| Name)
		.collect();

	let mut Out = Token::new();

	for Each in &Projection.Module.Type {
		Out.extend(One(Each, &Projection.Module.Type, &Collide)?);
	}

	Ok(Out)
}

/// Lower one type.
fn One(
	Type:&Type,
	Known:&[Type],
	Collide:&BTreeSet<String>,
) -> Result<Token, String> {
	let Name = Ident::new(&Type.Name, Span::call_site());

	let Context =
		Context { Collide, Field:&Type.Field, Known, Owner:&Type.Name };

	let mut Field = Token::new();

	let mut Scalar = true;

	for Each in &Type.Field {
		let FieldName = Ident::new(&Snake(&Each.Name), Span::call_site());

		let FieldType = Rust(&Each.Type)?;

		match Each.Type.as_str() {
			"U32" | "I32" | "Boolean" => {},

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
		match &Each.Delegate {
			Some(Base) => {
				Method.extend(Delegate_(Each, Base, &Context)?);

				continue;
			},

			None => {},
		}

		let Body = M!(Take_Some_Or(&Each.Body, Body, {
			Unsupported.push(Snake(&Each.Name));

			continue;
		}));

		match Each.Kind {
			Kind::Static => {
				Free.extend(Operation_(Each, Body, &Name, &Context)?)
			},

			Kind::Instance => {
				Method.extend(Operation_(Each, Body, &Name, &Context)?)
			},
		}
	}

	// A service is an identity, not a shape. It is emitted as a marker type
	// carrying the two strings that matter: the key the dependency graph looks
	// up, and the contract that says what the service offers. Emitting it as a
	// struct with fields would invent state it does not have.
	match &Type.Service {
		Some(One) => {
			let Identity = Literal::string(&One.Identity);

			let Contract = Literal::string(&One.Contract);

			return Ok(quote! {
				/// A service identity.
				#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
				pub struct #Name;

				impl #Name {
					/// The key this service is registered and looked up under.
					pub const IDENTITY:&str = #Identity;

					/// The contract this service is parameterised with.
					pub const CONTRACT:&str = #Contract;
				}
			});
		},

		None => {},
	}

	// A string enum states text, not numbers, so it has no discriminant and no
	// numeric conversion. What it does need is the mapping back to the text the
	// source wrote, because that text is what crosses a wire.
	if Type.Variant.iter().any(|One| One.Text.is_some()) {
		let mut Variant = Token::new();

		let mut All = Token::new();

		let mut Written = Token::new();

		let mut Arm = Token::new();

		for One in &Type.Variant {
			let VariantName = Ident::new(&One.Name, Span::call_site());

			let Text = One.Text.clone().unwrap_or_else(|| One.Name.clone());

			let Literal_ = Literal::string(&Text);

			Variant.extend(quote! { #VariantName, });

			All.extend(quote! { Self::#VariantName, });

			Written.extend(quote! { Self::#VariantName => #Literal_, });

			Arm.extend(quote! {
				#Literal_ => ::core::result::Result::Ok(Self::#VariantName),
			});
		}

		return Ok(quote! {
			#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
			pub enum #Name {
				#Variant
			}

			impl #Name {
				/// Every variant the source declares, in source order.
				pub const ALL:&[Self] = &[#All];

				/// The text the source states for this variant.
				pub fn as_str(&self) -> &'static str {
					match self {
						#Written
					}
				}
			}

			impl ::core::convert::TryFrom<&str> for #Name {
				type Error = ();

				fn try_from(Text:&str) -> ::core::result::Result<Self, ()> {
					match Text {
						#Arm
						_ => ::core::result::Result::Err(()),
					}
				}
			}
		});
	}

	// An enum is projected as its variants and nothing else: no fields, no
	// methods, no construction. Its numbering is the source's own, because
	// those numbers cross a wire - `MarkerSeverity` declares 1, 2, 4 and 8, and
	// compacting them would change what every existing message means.
	if !Type.Variant.is_empty() {
		let mut Variant = Token::new();

		let mut All = Token::new();

		let mut Arm = Token::new();

		for One in &Type.Variant {
			let VariantName = Ident::new(&One.Name, Span::call_site());

			let Value = Literal::i64_unsuffixed(One.Value);

			let Match = Literal::u8_suffixed(One.Value as u8);

			Variant.extend(quote! { #VariantName = #Value, });

			All.extend(quote! { Self::#VariantName, });

			Arm.extend(quote! {
				#Match => ::core::result::Result::Ok(Self::#VariantName),
			});
		}

		return Ok(quote! {
			#[repr(u8)]
			#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
			pub enum #Name {
				#Variant
			}

			impl #Name {
				/// Every variant the source declares, in source order.
				pub const ALL:&[Self] = &[#All];
			}

			impl ::core::convert::TryFrom<u8> for #Name {
				type Error = u8;

				/// A variant name can shadow an associated item - this very
				/// enum declares `Error` - so the error type is spelled
				/// directly rather than as `Self::Error`.
				fn try_from(Value:u8) -> ::core::result::Result<Self, u8> {
					match Value {
						#Arm
						_ => ::core::result::Result::Err(Value),
					}
				}
			}

			impl ::core::convert::From<#Name> for u8 {
				fn from(Value:#Name) -> u8 {
					Value as u8
				}
			}
		});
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

/// Spell one type, allowing the operation's own generic parameters.
///
/// A type parameter is a name the source declared and the consumer emitted, so
/// it is spelled as an identifier rather than looked up. `Rust` refuses an
/// unknown name precisely so that this one case has to be written down instead
/// of happening by accident.
fn Spell(
	Type:&str,
	Parameter:&BTreeSet<String>,
	Context:&Context<'_>,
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
					let Inner = Spell(Inner, Parameter, Context)?;

					return Ok(quote!(::std::vec::Vec<#Inner>));
				},

				None => {},
			}

			match Type.strip_prefix("Option:") {
				Some(Inner) => {
					let Inner = Spell(Inner, Parameter, Context)?;

					return Ok(quote!(::core::option::Option<#Inner>));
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
						let Each = Spell(Each, Parameter, Context)?;

						Spelled.extend(quote!(#Each,));
					}

					let Return = Spell(Return, Parameter, Context)?;

					return Ok(quote!(
						::std::boxed::Box<dyn ::core::ops::Fn(#Spelled) -> #Return>
					));
				},

				None => {},
			}

			Named(Type, Context)
		},
	}
}

/// The consumer's spelling of one operation.
///
/// A static becomes a free function, so a name that two types share must be
/// qualified by its type. Only the colliding names are qualified: the rest
/// keep the plain spelling every existing caller uses.
fn Operation_Name(
	Operation:&Operation,
	Owner:&str,
	Context:&Context<'_>,
) -> String {
	let Name = Snake(&Operation.Name);

	match (&Operation.Kind, Context.Collide.contains(&Name)) {
		(Kind::Static, true) => format!("{}_{Name}", Snake(Owner)),

		_ => Name,
	}
}

/// Lower one realised member.
fn Operation_(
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
	let Generic:BTreeSet<String> =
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

/// Lower the all-defaults companion, when every parameter has a default.
///
/// Rust has no default arguments, so the faithful projection is the full-arity
/// function plus one companion that supplies every default at once. A partial
/// default set has no representable call, and this lowering refuses it.
fn Default_(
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

/// Lower one inherited instance operation as a forwarding function.
///
/// The base value is built from the flattened fields, so this wrapper is the
/// only code that knows the inheritance existed. Statics need no wrapper: they
/// are already free functions in the consumer's scope.
fn Delegate_(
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

/// Lower one instruction.
fn Step_(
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
				Step.extend(Step_(Each, Context)?);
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
				Then_.extend(Step_(Each, Context)?);
			}

			let mut Otherwise_ = Token::new();

			for Each in Otherwise {
				Otherwise_.extend(Step_(Each, Context)?);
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
fn Value_(
	Expression:&Expression,
	Context:&Context<'_>,
) -> Result<Token, String> {
	match Expression {
		Expression::Member { Target, Name } => {
			let Target = Value_(Target, Context)?;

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
			let Left = Value_(Left, Context)?;

			let Right = Value_(Right, Context)?;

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

				let Value = Value_(&Named.Value, Context)?;

				Init.extend(quote! { #Name:#Value, });
			}

			Ok(quote!(#Spelled { #Init }))
		},

		Expression::Arithmetic { Operator, Left, Right } => {
			let Left = Value_(Left, Context)?;

			let Right = Value_(Right, Context)?;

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
			let Value = Value_(Value, Context)?;

			Ok(quote!((#Value as i32)))
		},

		Expression::Not { Value } => {
			let Value = Value_(Value, Context)?;

			Ok(quote!(!(#Value)))
		},

		Expression::IsNone { Value } => {
			let Value = Value_(Value, Context)?;

			Ok(quote!((#Value).is_none()))
		},

		Expression::Some { Value } => {
			let Value = Value_(Value, Context)?;

			// Promotion clones: the argument may be a borrowed parameter or the
			// receiver, and the callee declared an owned optional. Every
			// projected type derives `Clone`, and a scalar clone is free.
			Ok(quote!(::core::option::Option::Some((#Value).clone())))
		},

		Expression::Length { Target } => {
			let Target = Value_(Target, Context)?;

			// The container's own operation, not a field: `length` on an array
			// is its element count on both sides, so no bound and no copy.
			Ok(quote!((#Target).len()))
		},

		Expression::Invoke { Callee, Argument } => {
			let Callee = Value_(Callee, Context)?;

			let mut Spelled = Token::new();

			for Each in Argument {
				let Each = Value_(Each, Context)?;

				Spelled.extend(quote!(#Each,));
			}

			Ok(quote!((#Callee)(#Spelled)))
		},

		Expression::Narrowed { Value, Name } => {
			let Value = Value_(Value, Context)?;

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
			let Left = Value_(Left, Context)?;

			let Right = Value_(Right, Context)?;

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
			let Left = Value_(Left, Context)?;

			let Right = Value_(Right, Context)?;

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

				let Value = Value_(Value, Context)?;

				Init.extend(quote! { #FieldName:#Value, });
			}

			Ok(quote!(#Spelled { #Init }))
		},
	}
}

/// Lower a call's arguments, comma-separated and ready to interpolate.
fn Argument_(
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

/// The Rust type one projected type names, resolving the selected type itself.
///
/// A projection names its own type in parameter and return positions, and that
/// name is not in the primitive table: it is the struct being emitted.
fn Named(Type:&str, Context:&Context<'_>) -> Result<Token, String> {
	match Type.strip_prefix("Option:") {
		Some(Inner) => {
			let Inner = Named(Inner, Context)?;

			return Ok(quote!(::core::option::Option<#Inner>));
		},

		None => {},
	}

	match Context.Known.iter().any(|Each| Each.Name == Type) {
		true => {
			let Ident = Ident::new(Type, Span::call_site());

			Ok(quote!(#Ident))
		},

		false => Rust(Type),
	}
}

/// The Rust type one projected type names.
fn Rust(Type:&str) -> Result<Token, String> {
	match Type.strip_prefix("Option:") {
		Some(Inner) => {
			let Inner = Rust(Inner)?;

			return Ok(quote!(::core::option::Option<#Inner>));
		},

		None => {},
	}

	// A container recurses into its element, so `Vec<U32>` is `Vec<u32>` and
	// `Vec<Position>` is `Vec<Position>`. Spelling the container here rather
	// than at every call site is what lets the producer name one without
	// knowing the consumer's path to `Vec`.
	match Type.strip_prefix("Vec<").and_then(|Each| Each.strip_suffix('>')) {
		Some(Inner) => {
			let Inner = Rust(Inner)?;

			return Ok(quote!(::std::vec::Vec<#Inner>));
		},

		None => {},
	}

	// A callback is a value, so it is boxed: `Box<dyn Fn(..) -> ..>` covers
	// storing, returning and calling it later, which `impl Fn` would reject.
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

			for Each in Argument.split(',').filter(|Each| !Each.is_empty()) {
				let Each = Rust(Each)?;

				Spelled.extend(quote!(#Each,));
			}

			let Return = Rust(Return)?;

			return Ok(quote!(
				::std::boxed::Box<dyn ::core::ops::Fn(#Spelled) -> #Return>
			));
		},

		None => {},
	}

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

	/// The variants, when the declaration is an enum rather than a class.
	///
	/// An older plan has no such field and is a class, so the default is empty
	/// and the discriminator is the list itself.
	#[serde(default)]
	Variant:Vec<Variant>,

	/// The service, when the declaration is a `createDecorator` binding.
	#[serde(default)]
	Service:Option<Service>,
}

/// One service identity.
#[derive(Deserialize)]
struct Service {
	/// The identity string the dependency graph looks up.
	Identity:String,

	/// The contract the decorator was parameterised with.
	Contract:String,
}

/// One enum variant.
#[derive(Deserialize)]
struct Variant {
	/// The variant name, in upstream spelling.
	Name:String,

	/// The discriminant the source states.
	Value:i64,

	/// The text, when the source states a string value.
	#[serde(default)]
	Text:Option<String>,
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

	/// The upstream default, when the parameter has one.
	Default:Option<Expression>,

	/// Whether the body writes to it, so the binding must be `mut`.
	#[serde(default)]
	Mutable:bool,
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

	/// The operation's type parameters, in source order.
	#[serde(default)]
	TypeParameter:Vec<String>,

	/// The base type this operation is inherited from, when it is.
	Delegate:Option<String>,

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

		/// Whether a later statement assigns to the name.
		#[serde(default)]
		Mutable:bool,
	},

	/// Declare one local without a value.
	Declare {
		/// The declared name.
		Name:String,

		/// The projected type from the annotation.
		Type:String,
	},

	/// Assign to a local declared earlier.
	Assign {
		/// The assigned name.
		Name:String,

		/// The assigned value.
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

	/// Append one value to an array.
	Push {
		/// The array being appended to.
		Target:Expression,

		/// The value appended.
		Value:Expression,
	},

	/// Repeat while one expression holds.
	While {
		/// The condition, re-evaluated before each iteration.
		Condition:Expression,

		/// The steps of one iteration.
		Body:Vec<Instruction>,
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

	/// The absent value.
	Null,

	/// A numeric constant.
	Number {
		/// The constant's value.
		Value:i64,
	},

	/// A string constant.
	Text {
		/// The constant's value.
		Value:String,
	},

	/// Join two values as text.
	Concat {
		/// The left operand.
		Left:Box<Expression>,

		/// The right operand.
		Right:Box<Expression>,
	},

	/// Build a record from named fields.
	Record {
		/// The fields, in source order.
		Field:Vec<RecordField>,
	},

	/// Add, subtract or multiply two numbers.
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

	/// `!value` over a boolean.
	Not {
		/// The negated value.
		Value:Box<Expression>,
	},

	/// `!value` over an optional value.
	IsNone {
		/// The tested value.
		Value:Box<Expression>,
	},

	/// `Some(value)`.
	Some {
		/// The wrapped value.
		Value:Box<Expression>,
	},

	/// Read a field through a presence check.
	Narrowed {
		/// The optional value being narrowed.
		Value:Box<Expression>,

		/// The field read after the check.
		Name:String,
	},

	/// The element count of an array: `target.length`.
	Length {
		/// The array whose count is read.
		Target:Box<Expression>,
	},

	/// Invoke a value: `callee(argument, ..)`.
	Invoke {
		/// The value being called.
		Callee:Box<Expression>,

		/// The arguments, in source order.
		Argument:Vec<Expression>,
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

	/// Invoke one realised static operation of this projection.
	Call {
		/// The type that declares it.
		Target:String,

		/// The operation name.
		Method:String,

		/// The arguments.
		Argument:Vec<Expression>,
	},

	/// Invoke a realised instance operation on the receiver.
	Method {
		/// The operation name.
		Name:String,

		/// The arguments.
		Argument:Vec<Expression>,
	},

	/// Call one qualified intrinsic.
	Intrinsic {
		/// Which intrinsic.
		Intrinsic:Intrinsic,

		/// The arguments.
		Argument:Vec<Expression>,
	},

	/// Construct the selected type from its fields.
	Construct {
		/// The type being constructed.
		Type:String,

		/// The field values, in the projected field order.
		Argument:Vec<Expression>,
	},
}

/// One named value in a record literal.
#[derive(Deserialize)]
struct RecordField {
	/// The key, in upstream spelling.
	Name:String,

	/// The value.
	Value:Expression,
}

/// An arithmetic operation the consumer has a lowering for.
#[derive(Deserialize)]
enum Arithmetic {
	/// `a + b` over signed operands.
	Add,

	/// `a - b` over signed operands.
	Subtract,

	/// `a * b` over signed operands.
	Multiply,

	/// `a + b` over unsigned operands, saturating at the domain edge.
	SaturatingAdd,

	/// `a - b` over unsigned operands, saturating at zero.
	SaturatingSubtract,
}

/// A qualified intrinsic the consumer has a lowering for.
#[derive(Deserialize)]
enum Intrinsic {
	/// `Math.max(a, b)`
	Max,

	/// `Math.min(a, b)`
	Min,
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

#[cfg(test)]
/// Proves that `Plan` refuses a foreign schema and malformed input by name.
mod Test {
	use super::*;

	/// A foreign schema is refused and names both the bad schema and the
	/// regeneration command.
	#[test]
	fn a_plan_that_declares_another_schema_is_refused() {
		let Why = Plan(r#"{"Schema":"Land.BehaviouralIR/9"}"#)
			.expect_err("a foreign schema must not expand");

		assert!(Why.contains("Land.BehaviouralIR/9"), "{Why}");

		assert!(Why.contains("Maintain Derive"), "{Why}");
	}

	/// Invalid JSON is refused with a message naming the JSON failure.
	#[test]
	fn a_plan_that_is_not_json_is_refused_by_name() {
		let Why = Plan("not json").expect_err("invalid JSON must not expand");

		assert!(Why.contains("not valid JSON"), "{Why}");
	}

	/// A plan with no schema field is refused as a schema mismatch.
	#[test]
	fn a_plan_without_a_schema_is_refused() {
		let Why = Plan(r#"{"Module":{"Type":[]}}"#)
			.expect_err("no schema must not expand");

		assert!(Why.contains("declares schema"), "{Why}");
	}
}

//! # Lowering::Type::One: lower one type.

use bbtree::unsync::BBTreeSet;
use proc_macro2::{Ident, Literal, Span, TokenStream as Token};
use quote::quote;
use crate::Model::Operation::Kind::Enum as Kind;
use crate::Model::Shape::Type::Struct as Type;
use super::Rust::Fn as Rust;
use super::Snake::Fn as Snake;
use super::super::Contract::Context::Struct as Context;
use super::super::Operation::Delegate::Fn as Delegate_;
use super::super::Operation::Lower::Fn as Operation_;

/// Lower one type.
pub(crate) fn Fn(
	Type:&Type,
	Known:&[Type],
	Collide:&BBTreeSet<String>,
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

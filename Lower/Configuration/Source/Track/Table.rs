//! # Track::Table: the provider registration table, read from its declaration
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<Vec<Provider::Struct>, String>`: finds the
//!   `REGISTRATION` const, requires an array (or a reference to one) of `(wire,
//!   ProviderType::Enum::<Kind>)` pairs, and returns the rows in source order
//!   with `Realization` set to `CreateProviderEffect`.
//! - `MUST` read each row structurally from the parsed file, not from text
//!   (mechanism: `syn` expressions).
//! - Refuses a missing `REGISTRATION` const, a value that is not an array, a
//!   row that is not a two-element tuple, a non-string wire, a provider path
//!   other than `ProviderType::Enum::<Kind>`, a duplicate wire, and an empty
//!   table by returning `Err` (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not validate that the provider kind is an existing
//!   `ProviderType::Enum` variant; it records the final path segment as
//!   written.
//! - Does not check the const's type or visibility, and the first
//!   `REGISTRATION` const found wins.
//! - Does not verify that the registration predicate accepts each row; `Derive`
//!   does.
//!
//! Because: the table is the single declaration of wire to provider kind, so
//! reading it structurally lets the derivation check every row against the
//! registration predicate.
//!
//! Implementation detail: `Constant` is private and used by `Fn` alone.

use std::collections::BTreeSet;

use super::Provider;

/// The rows of one `REGISTRATION` table.
///
/// # Errors
///
/// Returns a message when `REGISTRATION` is missing, is not an array, has a
/// malformed row, names a duplicate wire, or declares no row.
pub fn Fn(Source:&syn::File) -> Result<Vec<Provider::Struct>, String> {
	let Expression = Constant(Source)?;

	let Array = match Expression {
		syn::Expr::Reference(Each) => {
			match &*Each.expr {
				syn::Expr::Array(Each) => Each,

				_ => return Err("`REGISTRATION` is not an array".to_string()),
			}
		},

		syn::Expr::Array(Each) => Each,

		_ => return Err("`REGISTRATION` is not an array".to_string()),
	};

	let mut Rows:Vec<Provider::Struct> = Vec::new();

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Each in &Array.elems {
		let Tuple = match Each {
			syn::Expr::Tuple(Each) => Each,

			_ => return Err("a registration row is not a pair".to_string()),
		};

		match Tuple.elems.len() {
			2 => {},

			_ => return Err("a registration row is not a pair".to_string()),
		}

		let mut Parts = Tuple.elems.iter();

		let Wire = match Parts.next() {
			Some(syn::Expr::Lit(Each)) => {
				match &Each.lit {
					syn::Lit::Str(Value) => Value.value(),

					_ => {
						return Err(
							"a registration wire is not a string".to_string()
						);
					},
				}
			},

			_ => return Err("a registration wire is not a string".to_string()),
		};

		let Kind = match Parts.next() {
			Some(syn::Expr::Path(Each)) => {
				let Segments:Vec<String> = Each
					.path
					.segments
					.iter()
					.map(|One| One.ident.to_string())
					.collect();

				match Segments.as_slice() {
					[First, Second, Third]
						if First == "ProviderType" && Second == "Enum" =>
					{
						Third.clone()
					},

					_ => {
						return Err(format!(
							"`{Wire}` does not name a provider kind"
						));
					},
				}
			},

			_ => return Err(format!("`{Wire}` does not name a provider kind")),
		};

		match Seen.insert(Wire.clone()) {
			true => {},

			false => return Err(format!("duplicate wire: {Wire}")),
		}

		Rows.push(Provider::Struct {
			Provider:Kind,

			Realization:"CreateProviderEffect".to_string(),

			Wire,
		});
	}

	match Rows.is_empty() {
		true => Err("`REGISTRATION` declares no row".to_string()),

		false => Ok(Rows),
	}
}

/// The expression the `REGISTRATION` const declares.
fn Constant(Source:&syn::File) -> Result<&syn::Expr, String> {
	for Each in &Source.items {
		let syn::Item::Const(Value) = Each else {
			continue;
		};

		match Value.ident == "REGISTRATION" {
			true => return Ok(Value.expr.as_ref()),

			false => {},
		}
	}

	Err("no `REGISTRATION` table".to_string())
}

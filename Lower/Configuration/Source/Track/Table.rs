//! # Track::Table: the provider registration table, read from its declaration
//!
//! ## What this is
//!
//! Reads the `REGISTRATION` const of the registration module - an array of
//! `(wire, ProviderType::Enum::Kind)` pairs - and returns the ordered rows.
//!
//! ## Why it exists
//!
//! Thirty-four arms used to state one decision thirty-four times. The table
//! states it once, and the dispatch is generated from it. Reading the table
//! structurally is what lets the derivation check every row against the
//! predicate that claims it, so a row can never be silently unclaimed.
//!
//! ## What it refuses
//!
//! - A duplicate wire: two rows for one method is an ambiguity, not a table.
//! - A non-literal wire or a non-enum provider: the row is an error naming it.
//! - An empty table: a registration module with no row is a mistake.
//! - A different path: only `ProviderType::Enum::<Kind>` is a provider kind.

use std::collections::BTreeSet;

use super::Provider;

/// The rows of one `REGISTRATION` table.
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
			Wire,

			Provider:Kind,

			Realization:"CreateProviderEffect".to_string(),
		});
	}

	match Rows.is_empty() {
		true => Err("`REGISTRATION` declares no row".to_string()),

		false => Ok(Rows),
	}
}

/// The expression one const declares.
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

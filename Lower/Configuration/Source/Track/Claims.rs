//! # Track::Claims: the effect-claim table, read from its declaration
//!
//! ## Contract
//!
//! - `Table`: domain name to the ordered `(method, kind)` rows that domain
//!   claims.
//! - `Fn(Source) -> Result<Table, String>`: finds the `Rows` const, requires a
//!   reference to (or a bare) array of `(domain, method, kind)` string triples,
//!   and returns the rows grouped by domain in source order.
//! - `MUST` keep only the kinds `Exact`, `Prefix`, `Suffix` and `Gate`, and
//!   refuse any other kind naming the domain and method (mechanism: `match`).
//! - Refuses a missing `Rows` const, a value that is not an array, a row that
//!   is not a string triple and a duplicate `(domain, method, kind)` row by
//!   returning `Err` (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not validate that the kinds agree with the generated `Claims`,
//!   `Kinds` and `Matches` functions; the derivation reads `Rows` as the one
//!   authority.
//! - Does not check the const's type or visibility, and the first `Rows` const
//!   found wins.
//!
//! Because: the dispatcher's `Matches` predicates now delegate to
//! `EffectClaims`, so the derived model must read the same table to keep the
//! predicate, the handler arms and the findings in step.
//!
//! Implementation detail: `Constant` and `Text` are private and used by `Fn`
//! alone.

use std::collections::{BTreeMap, BTreeSet};

/// Domain name to the ordered `(method, kind)` rows that domain claims.
pub type Table = BTreeMap<String, Vec<(String, String)>>;

/// The claims one `Rows` table declares.
///
/// # Errors
///
/// Returns a message when `Rows` is missing, is not an array, has a malformed
/// row, uses an unknown kind or repeats a row.
pub fn Fn(Source:&syn::File) -> Result<Table, String> {
	let Array = match Constant(Source)? {
		syn::Expr::Reference(Each) => {
			match &*Each.expr {
				syn::Expr::Array(Each) => Each,

				_ => return Err("`Rows` is not an array".to_string()),
			}
		},

		syn::Expr::Array(Each) => Each,

		_ => return Err("`Rows` is not an array".to_string()),
	};

	let mut Table:Table = std::collections::BTreeMap::new();

	let mut Seen:BTreeSet<(String, String, String)> = BTreeSet::new();

	for Each in &Array.elems {
		let Tuple = match Each {
			syn::Expr::Tuple(Each) => Each,

			_ => return Err("a claim row is not a triple".to_string()),
		};

		match Tuple.elems.len() {
			3 => {},

			_ => return Err("a claim row is not a triple".to_string()),
		}

		let mut Parts = Tuple.elems.iter();

		let Domain = Text(Parts.next())?;

		let Method = Text(Parts.next())?;

		let Kind = Text(Parts.next())?;

		match Kind.as_str() {
			"Exact" | "Prefix" | "Suffix" | "Gate" => {},

			_ => {
				return Err(format!(
					"unknown claim kind `{Kind}` for `{Domain}`/`{Method}`"
				));
			},
		}

		match Seen.insert((Domain.clone(), Method.clone(), Kind.clone())) {
			true => {
				Table.entry(Domain).or_default().push((Method, Kind));
			},

			false => {
				return Err(format!(
					"duplicate claim row: {Domain}/{Method}/{Kind}"
				));
			},
		}
	}

	Ok(Table)
}

/// The expression the `Rows` const declares.
fn Constant(Source:&syn::File) -> Result<&syn::Expr, String> {
	for Each in &Source.items {
		let syn::Item::Const(Value) = Each else {
			continue;
		};

		match Value.ident == "Rows" {
			true => return Ok(Value.expr.as_ref()),

			false => {},
		}
	}

	Err("no `Rows` claim table".to_string())
}

/// The string literal one tuple element is.
fn Text(Element:Option<&syn::Expr>) -> Result<String, String> {
	let Some(syn::Expr::Lit(Each)) = Element else {
		return Err("a claim field is not a string".to_string());
	};

	match &Each.lit {
		syn::Lit::Str(Value) => Ok(Value.value()),

		_ => Err("a claim field is not a string".to_string()),
	}
}

//! # Track::Declaration::Claims::Fn: the claims one `Rows` table declares.

use std::collections::{BTreeMap, BTreeSet};
use super::Table::Type as Table;
use super::Constant::Fn as Constant;
use super::Text::Fn as Text;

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

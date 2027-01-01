//! # Track::Declaration::Table::Fn: the rows of the registration leaf's `Const` table.

/// The rows of the `REGISTRATION` table, read from the registration leaf's
/// `Const` const.
///
/// # Errors
///
/// Returns a message when the `Const` const (the `REGISTRATION` table) is
/// missing, is not an array, has a malformed row, names a duplicate wire, or
/// declares no row.
pub fn Fn(Source: &syn::File) -> Result<Vec<Provider::ModelProvider>, String> {
	let Array = match Constant(Source)? {
		syn::Expr::Reference(Each) => {
			match &*Each.expr {
				syn::Expr::Array(Each) => Each,

				_ => return Err("`REGISTRATION` is not an array".to_string()),
			}
		},

		syn::Expr::Array(Each) => Each,

		_ => return Err("`REGISTRATION` is not an array".to_string()),
	};

	let mut Rows: Vec<Provider::ModelProvider> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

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
				let Segments: Vec<String> = Each
					.path
					.segments
					.iter()
					.map(|One| One.ident.to_string())
					.collect();

				match Segments.as_slice() {
					[First, Second, Third]
						if First == "ProviderType"
							&& Second == "DTOProviderType" =>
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

		Rows.push(Provider::ModelProvider {
			Provider: Kind,

			Realization: "CreateProviderEffect".to_string(),

			Wire,
		});
	}

	match Rows.is_empty() {
		true => Err("`REGISTRATION` declares no row".to_string()),

		false => Ok(Rows),
	}
}

use bbtree::unsync::BBTreeSet;

use super::Constant::Fn as Constant;
use crate::Track::Model::Provider;

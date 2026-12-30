//! # Track::Declaration::Claims::Fn: the claims one `Rows` table declares.

/// The claims one `Rows` table declares.
///
/// # Errors
///
/// Returns a message when `Rows` is missing, is not an array or compact
/// `Build_Rows` table, has a malformed row, uses an unknown kind or repeats a
/// row.
pub fn Fn(Source:&syn::File) -> Result<Table, String> {
	let Expression = Constant(Source)?;

	let Array = match Expression {
		syn::Expr::Reference(Each) => {
			match &*Each.expr {
				syn::Expr::Array(Each) => Some(Each),

				_ if Builds_Rows(&Each.expr) => None,

				_ => return Err("`Rows` is not an array".to_string()),
			}
		},

		syn::Expr::Array(Each) => Some(Each),

		_ if Builds_Rows(Expression) => None,

		_ => return Err("`Rows` is not an array".to_string()),
	};

	let mut Table:Table = BBTreeMap::new();

	let mut Seen:BBTreeSet<(String, String, String)> = BBTreeSet::new();

	if let Some(Array) = Array {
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

			Insert_Row(&mut Table, &mut Seen, Domain, Method, Kind)?;
		}

		return Ok(Table);
	}

	let Compact_Error = || {
		"compact `STRINGS`/`ROW_DOMAIN`/`ROW_METHOD`/`ROW_KIND` tables are missing or malformed"
			.to_string()
	};

	let Strings = Array_Items(Source, "STRINGS")
		.and_then(Strings_From)
		.ok_or_else(Compact_Error)?;

	let Domains = Array_Items(Source, "ROW_DOMAIN")
		.and_then(Indices_From)
		.ok_or_else(Compact_Error)?;

	let Methods = Array_Items(Source, "ROW_METHOD")
		.and_then(Indices_From)
		.ok_or_else(Compact_Error)?;

	let Kinds = Array_Items(Source, "ROW_KIND")
		.and_then(Indices_From)
		.ok_or_else(Compact_Error)?;

	if Domains.len() != Methods.len() || Methods.len() != Kinds.len() {
		return Err(Compact_Error());
	}

	for Index in 0..Domains.len() {
		let Domain = Strings
			.get(Domains[Index])
			.cloned()
			.ok_or_else(Compact_Error)?;

		let Method = Strings
			.get(Methods[Index])
			.cloned()
			.ok_or_else(Compact_Error)?;

		let Kind = Strings
			.get(Kinds[Index])
			.cloned()
			.ok_or_else(Compact_Error)?;

		Insert_Row(&mut Table, &mut Seen, Domain, Method, Kind)?;
	}

	Ok(Table)
}

fn Insert_Row(
	Table:&mut Table,

	Seen:&mut BBTreeSet<(String, String, String)>,

	Domain:String,

	Method:String,

	Kind:String,
) -> Result<(), String> {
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

			Ok(())
		},

		false => {
			Err(format!(
				"duplicate claim row: {Domain}/{Method}/{Kind}"
			))
		},
	}
}

fn Builds_Rows(Expression:&syn::Expr) -> bool {
	match Expression {
		syn::Expr::Reference(Each) => Builds_Rows(&Each.expr),

		syn::Expr::Call(Each) => {
			match &*Each.func {
				syn::Expr::Path(Path) => Path.path.is_ident("Build_Rows"),

				_ => false,
			}
		},

		_ => false,
	}
}

fn Array_Items<'a>(Source:&'a syn::File, Name:&str) -> Option<&'a syn::ExprArray> {
	for Item in &Source.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != Name {
			continue;
		}

		return match &*Constant.expr {
			syn::Expr::Reference(Reference) => {
				match &*Reference.expr {
					syn::Expr::Array(Array) => Some(Array),

					_ => None,
				}
			},

			syn::Expr::Array(Array) => Some(Array),

			_ => None,
		};
	}

	None
}

fn Strings_From(Array:&syn::ExprArray) -> Option<Vec<String>> {
	Array
		.elems
		.iter()
		.map(|Element| {
			match Element {
				syn::Expr::Lit(Literal) => {
					match &Literal.lit {
						syn::Lit::Str(Text) => Some(Text.value()),

						_ => None,
					}
				},

				_ => None,
			}
		})
		.collect()
}

fn Indices_From(Array:&syn::ExprArray) -> Option<Vec<usize>> {
	Array
		.elems
		.iter()
		.map(|Element| {
			match Element {
				syn::Expr::Lit(Literal) => {
					match &Literal.lit {
						syn::Lit::Int(Value) => Value.base10_parse::<usize>().ok(),

						_ => None,
					}
				},

				_ => None,
			}
		})
		.collect()
}

use super::{Constant::Fn as Constant, Table::Type as Table, Text::Fn as Text};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

//! # Protocol::Priority: the method lanes, read from their table
//!
//! ## What this is
//!
//! The wire methods `ResolveMethodPriority` assigns a scheduler lane, with the
//! lane each one gets.
//!
//! ## Why it exists
//!
//! This is a second method selector keyed by the same wire names Track
//! dispatches on: `FileSystem.ReadFile` is both a Track operation and a lane
//! entry, and nothing ties the two together. A method Track dispatches but this
//! table does not name silently takes the default lane, which is a scheduling
//! decision made by omission. Reading the table makes the explicit lanes and
//! the omissions separable.
//!
//! ## What it refuses
//!
//! - A guessed lane: only an arm of the outer match contributes.
//! - A default as an entry: the `_ => Normal` fallback is not a row, so the
//!   difference between "named Normal" and "fell through" stays visible.
//! - A silent empty answer.

use std::path::Path;

use crate::Track::Patterns;

/// The table, relative to Mountain's root.
pub const SOURCE:&str =
	"Configuration/Source/RPC/EchoAction/ResolveMethodPriority.rs";

/// One method and its lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The wire method.
	pub Method:String,

	/// `High`, `Low` or `Normal`.
	pub Lane:String,
}

/// The explicit lane assignments, in source order.
pub fn Fn(Root:&Path) -> Result<Vec<Struct>, Vec<String>> {
	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let Function = match crate::Track::Function::Fn(&Parsed, "Fn") {
		Some(Each) => Each,

		None => {
			return Err(vec![format!("`{SOURCE}` has no `Fn`")]);
		},
	};

	// The subject here is `Method`, not `MethodName`, so `Track::Find` - which
	// matches the dispatcher's binding - cannot be used.
	let Match = {
		let mut Found = None;

		for Each in &Function.block.stmts {
			let syn::Stmt::Expr(syn::Expr::Match(Value), _) = Each else {
				continue;
			};

			Found = Some(Value);

			break;
		}

		match Found {
			Some(Each) => Each,

			None => {
				return Err(vec![format!(
					"`{SOURCE}` has no outer `match Method`"
				)]);
			},
		}
	};

	let mut Out:Vec<Struct> = Vec::new();

	for Arm in &Match.arms {
		let Lane = match &*Arm.body {
			syn::Expr::Path(Each) => {
				match Each.path.segments.last() {
					Some(One) => One.ident.to_string(),

					None => continue,
				}
			},

			syn::Expr::Block(Each) => {
				let Tail = match Each.block.stmts.last() {
					Some(syn::Stmt::Expr(Value, _)) => Value,

					_ => continue,
				};

				match Tail {
					syn::Expr::Path(Value) => {
						match Value.path.segments.last() {
							Some(One) => One.ident.to_string(),

							None => continue,
						}
					},

					_ => continue,
				}
			},

			_ => continue,
		};

		for Method in Patterns::Fn(&Arm.pat) {
			Out.push(Struct { Method, Lane:Lane.clone() });
		}
	}

	match Out.is_empty() {
		true => Err(vec![format!("`{SOURCE}` assigns no lane")]),

		false => Ok(Out),
	}
}

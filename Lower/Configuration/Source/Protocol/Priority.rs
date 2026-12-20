//! # Protocol::Priority: the method lanes, read from their table
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Vec<Struct>, Vec<String>>`: reads
//!   `ResolveMethodPriority.rs` under `Root`, finds its `Fn`, and pairs each
//!   string literal of every arm in the outer `match` with the lane the arm
//!   body returns.
//! - `MUST` read only the arms of the outer match; the `_ => Normal` fallback
//!   names no literal and so produces no row.
//! - Refuses a missing `Fn`, a missing outer `match`, and a table with no
//!   explicit lane by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not compare the lanes with the methods Track dispatches.
//! - An arm whose body is not a path, or a block ending in a path, is skipped
//!   rather than reported.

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

	/// The lane the arm returns, for example `High`, `Low` or `Normal`.
	pub Lane:String,
}

/// The explicit lane assignments, in source order.
pub fn Fn(Root:&Path) -> Result<Vec<Struct>, Vec<String>> {
	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let Function =
		M!(Take_Some_Or(crate::Track::Function::Fn(&Parsed, "Fn"), Each, {
			return Err(vec![format!("`{SOURCE}` has no `Fn`")]);
		}));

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

		M!(Take_Some_Or(Found, Each, {
			return Err(vec![format!(
				"`{SOURCE}` has no outer `match Method`"
			)]);
		}))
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
			Out.push(Struct { Lane:Lane.clone(), Method });
		}
	}

	match Out.is_empty() {
		true => Err(vec![format!("`{SOURCE}` assigns no lane")]),

		false => Ok(Out),
	}
}

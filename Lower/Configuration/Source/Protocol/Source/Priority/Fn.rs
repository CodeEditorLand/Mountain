//! # Protocol::Source::Priority::Fn: the explicit lane assignments, in source order.

/// The explicit lane assignments, in source order.
pub fn Fn(Root:&Path) -> Result<Vec<SourcePriorityRow>, Vec<String>> {

	let Parsed = crate::Track::Syntax::Read::Fn(&Root.join(SOURCE))?;

	let Function = M!(Take_Some_Or(
		crate::Track::Syntax::Function::Fn(&Parsed, "Fn"),

		Each,

		{
			return Err(vec![format!("`{SOURCE}` has no `Fn`")]);
		}
	));

	// The subject here is `Method`, not `MethodName`, so `Track::Syntax::Find`
	// - which matches the dispatcher's binding - cannot be used.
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

	let mut Out:Vec<SourcePriorityRow> = Vec::new();

	for Arm in &Match.arms {
		let Lane = match &*Arm.body {
			syn::Expr::Path(Each) => {
				match Each.path.segments.last() {
					Some(One) => One.ident.to_string(),

					None => continue,
				}
			},

			syn::Expr::Block(Each) => {
				match match Each.block.stmts.last() {
					Some(syn::Stmt::Expr(Value, _)) => Value,

					_ => continue,
				} {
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
			Out.push(SourcePriorityRow { Lane:Lane.clone(), Method });
		}
	}

	match Out.is_empty() {
		true => Err(vec![format!("`{SOURCE}` assigns no lane")]),

		false => Ok(Out),
	}
}

use std::path::Path;

use super::{Source::Const as SOURCE, Struct::SourcePriorityRow};

use crate::Track::Syntax::Patterns;

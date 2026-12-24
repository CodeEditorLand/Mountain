//! # Track::Predicate::Matches: the predicate one domain states


/// The recursive form one `Matches::Fn` body states.
pub fn Fn(
	Source:&syn::File,

	Table:&Table,
) -> Result<Predicate, String> {
	let Function =
		M!(Take_Some_Or(crate::Track::Syntax::Function::Fn(Source, "Fn"), Each, {
			return Err("no `Matches::Fn` function".to_string());
		}));

	match Function.block.stmts.as_slice() {
		// The body must be one expression. A statement before it is an effect
		// this reader does not model, so the claim becomes unreadable rather
		// than being taken from the tail alone.
		[syn::Stmt::Expr(Value, None)] => Ok(Forms::With::Fn(Value, Table)),

		[] => {
			Ok(Predicate::Unsupported("no tail expression".to_string()))
		},

		_ => {
			Ok(Predicate::Unsupported(
				"more than one statement".to_string(),
			))
		},
	}
}

use crate::Track::Declaration::Claims::Table::Type as Table;
use super::Enum::Type as Predicate;
use super::Forms;

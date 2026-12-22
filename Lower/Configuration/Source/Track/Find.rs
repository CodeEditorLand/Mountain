//! # Track::Find: the outer `match MethodName` of a block
//!
//! ## Contract
//!
//! - `Fn(Statements) -> Option<&syn::ExprMatch>`: the first top-level `match`
//!   statement in a block whose subject is the `MethodName` binding.
//! - Refuses a block with no such match by returning `None` (mechanism:
//!   `Option`); it does not fall back to the first match.
//! - `MUST NOT` read an inner match or a match on another subject (mechanism:
//!   the top-level statement scan and `IsMethod`).
//!
//! ## Limits
//!
//! - Reads top-level statements only; a match nested inside an expression is
//!   not found.

/// The outer `match MethodName` of one block.
pub fn Fn<'a>(Statements:&'a [syn::Stmt]) -> Option<&'a syn::ExprMatch> {

	for Each in Statements {
		let syn::Stmt::Expr(syn::Expr::Match(Value), _) = Each else {
			continue;
		};

		match IsMethod(&Value.expr) {
			true => return Some(Value),

			false => {},
		}
	}

	None
}

/// Whether an expression is the method-name binding.
///
/// Implementation detail: `IsMethod` is crate-private and shared with `Forms`.
pub(crate) fn IsMethod(Expression:&syn::Expr) -> bool {

	match Expression {
		syn::Expr::Path(Each) => {
			match Each.path.segments.last() {
				Some(Value) => Value.ident == "MethodName",

				None => false,
			}
		},

		_ => false,
	}
}

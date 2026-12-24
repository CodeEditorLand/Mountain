//! # Track::Syntax::Find::Fn: the outer `match MethodName` of one block.

use super::IsMethod::Fn as IsMethod;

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

//! # Track::Predicate::Forms::Claim::IsMethodArgument: whether one call argument is MethodName.

/// Whether one call argument is `MethodName`, optionally behind a reference.
pub(crate) fn Fn(Argument:Option<&syn::Expr>) -> bool {

	let Some(Argument) = Argument else {
		return false;
	};

	match Argument {
		syn::Expr::Reference(Each) => IsMethod(&Each.expr),

		_ => IsMethod(Argument),
	}
}

use crate::Track::Syntax::Find::IsMethod::Fn as IsMethod;

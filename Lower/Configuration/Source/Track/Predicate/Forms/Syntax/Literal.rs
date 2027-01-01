//! # Track::Predicate::Forms::Syntax::Literal: the string literal an expression is.

/// The string literal an expression is, when it is one.
pub(crate) fn Fn(Expression:&syn::Expr) -> Option<String> {

	match Expression {
		syn::Expr::Lit(Each) => {
			match &Each.lit {
				syn::Lit::Str(Value) => Some(Value.value()),

				_ => None,
			}
		},

		_ => None,
	}
}

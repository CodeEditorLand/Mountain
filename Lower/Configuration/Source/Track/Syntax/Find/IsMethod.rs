//! # Track::Syntax::Find::IsMethod: whether an expression is the method-name binding.

/// Whether an expression is the method-name binding.
///
/// Implementation detail: `IsMethod` is crate-private and shared with `Forms`.
pub(crate) fn Fn(Expression: &syn::Expr) -> bool {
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

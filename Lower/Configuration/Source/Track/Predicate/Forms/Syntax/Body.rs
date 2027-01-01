//! # Track::Predicate::Forms::Syntax::Body: the boolean an arm body states.

/// The boolean an arm body states, when it is a literal `true` or `false`.
pub(crate) fn Fn(Expression: &syn::Expr) -> Option<bool> {
	match Expression {
		syn::Expr::Block(Each) => {
			match Each.block.stmts.last() {
				Some(syn::Stmt::Expr(Value, None)) => Fn(Value),

				_ => None,
			}
		},

		syn::Expr::Paren(Each) => Fn(&Each.expr),

		syn::Expr::Lit(Each) => {
			match &Each.lit {
				syn::Lit::Bool(Bool) => Some(Bool.value),

				_ => None,
			}
		},

		_ => None,
	}
}

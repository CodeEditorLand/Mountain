//! # Track::Predicate::Forms::Claim::IsEffectClaims: whether an expression is the EffectClaims module path.

/// Whether an expression is the `EffectClaims` module path.
pub(crate) fn Fn(Expression:&syn::Expr) -> bool {

	let syn::Expr::Path(Each) = Expression else {
		return false;
	};

	match Each.path.segments.last() {
		Some(Value) => Value.ident == "EffectClaims",

		None => false,
	}
}

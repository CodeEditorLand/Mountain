//! # Track::Predicate::Forms::Claim::ClaimDomain: the domain of a Claims("Domain") method call.

/// The domain of a `Claims("Domain")` method call, when `Expression` is one.
pub(crate) fn Fn(Expression:&syn::Expr, Name:&str) -> Option<String> {

	let syn::Expr::MethodCall(Each) = Expression else {
		return None;
	};

	if Each.method.to_string() != Name || Each.args.len() != 1 {
		return None;
	}

	match IsEffectClaims(&Each.receiver) {
		true => {},

		false => return None,
	}

	let syn::Expr::Lit(Value) = Each.args.first()? else {
		return None;
	};

	match &Value.lit {
		syn::Lit::Str(Text) => Some(Text.value()),

		_ => None,
	}
}

use super::IsEffectClaims::Fn as IsEffectClaims;

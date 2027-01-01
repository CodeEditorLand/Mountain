//! # Track::Predicate::Forms::Claim::ClaimDomainCall: the domain and exactness of an EffectClaims call.

/// The domain and exactness of an `EffectClaims::Matches("Domain", MethodName)`
/// (every claim kind) or `EffectClaims::Claimed_Exact("Domain", MethodName)`
/// (exact claims only) call, when `Call` is one.
pub(crate) fn Fn(Call: &syn::ExprCall) -> Option<(String, bool)> {
	let syn::Expr::Path(Func) = &*Call.func else {
		return None;
	};

	let Segments: Vec<&syn::PathSegment> = Func.path.segments.iter().collect();

	let Last = Segments.last()?;

	let Previous = Segments.get(Segments.len().checked_sub(2)?)?;

	let Exact_Only = match (
		Previous.ident == "EffectClaims",
		Last.ident.to_string().as_str(),
	) {
		(true, "Matches") => false,

		(true, "Claimed_Exact") => true,

		_ => return None,
	};

	match Call.args.len() {
		2 => {},

		_ => return None,
	}

	let syn::Expr::Lit(Value) = Call.args.first()? else {
		return None;
	};

	let Domain = match &Value.lit {
		syn::Lit::Str(Text) => Text.value(),

		_ => return None,
	};

	match IsMethodArgument(Call.args.get(1)) {
		true => Some((Domain, Exact_Only)),

		false => None,
	}
}

use super::IsMethodArgument::Fn as IsMethodArgument;

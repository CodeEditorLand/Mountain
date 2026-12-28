//! # Track::Predicate::Forms::Claim::ClaimDomainCall: the domain of an EffectClaims::Matches call.

/// The domain of an `EffectClaims::Matches("Domain", MethodName)` call, when
/// `Call` is one.
pub(crate) fn Fn(Call:&syn::ExprCall) -> Option<String> {

	let syn::Expr::Path(Func) = &*Call.func else {
		return None;
	};

	let Segments:Vec<&syn::PathSegment> = Func.path.segments.iter().collect();

	let Last = Segments.last()?;

	let Previous = Segments.get(Segments.len().checked_sub(2)?)?;

	match (Previous.ident == "EffectClaims", Last.ident == "Matches") {
		(true, true) => {},

		_ => return None,
	}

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
		true => Some(Domain),

		false => None,
	}
}

use super::IsMethodArgument::Fn as IsMethodArgument;

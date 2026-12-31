//! # LibraryMountain::RPC::Generated::Dispatch::Resolve: classify a surface

use Hosted::ExtHostRPC::Split::Fn as Split;

use crate::Generated::RPC::{Find_Dispatch, GAPS, HANDLERS, METHODS};

use super::Outcome::DispatchOutcomeEnum as Outcome;

/// Classifies an exact `ExtHostRPC/<Shape>` or
/// `ExtHostRPC/<Shape>/$<method>` surface.
pub fn Fn(Surface:&str) -> Outcome {
	let Some((Shape, Method)) = Split(Surface) else {
		return Outcome::Discard("Malformed_Surface");
	};

	if let Some(Row) = GAPS.iter().find(|Row| Row.Shape == Shape.as_str()) {
		return Outcome::Gap(Row);
	}

	if let Some(Method) = Method {
		if let Some(Dispatch) = Find_Dispatch(Surface) {
			return super::Resolve_Handler::Fn(&Shape, Some(Dispatch));
		}

		if METHODS.iter().any(|Row| {
			Row.Shape == Shape.as_str() && Row.Method == Method.as_str()
		}) {
			return super::Resolve_Handler::Fn(&Shape, None);
		}

		return Outcome::Discard("Unknown_Method");
	}

	if HANDLERS.iter().any(|Row| Row.Surface == Surface) {
		return super::Resolve_Handler::Fn(&Shape, None);
	}

	Outcome::Discard("Unknown_Surface")
}

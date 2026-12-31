//! # LibraryMountain::RPC::Generated::Dispatch::Resolve_Method: classify a shape/method pair

use crate::Generated::RPC::{Dispatch_Method, GAPS, METHODS};

use super::Outcome::DispatchOutcomeEnum as Outcome;

/// Classifies a `MainThread*Shape` or `ExtHost*Shape` method pair.
pub fn Fn(Shape:&str, Method:&str) -> Outcome {
	if let Some(Row) = GAPS.iter().find(|Row| Row.Shape == Shape) {
		return Outcome::Gap(Row);
	}

	if let Some(Dispatch) = Dispatch_Method(Shape, Method) {
		return super::Resolve_Handler::Fn(Shape, Some(Dispatch));
	}

	if METHODS.iter().any(|Row| Row.Shape == Shape && Row.Method == Method) {
		return super::Resolve_Handler::Fn(Shape, None);
	}

	Outcome::Discard("Unknown_Method")
}

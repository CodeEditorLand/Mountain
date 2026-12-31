//! # LibraryMountain::RPC::Generated::Dispatch::Resolve_Handler: shape handler row lookup

use crate::Generated::RPC::{Dispatch as Dispatch_Row, HANDLERS};

use super::Outcome::DispatchOutcomeEnum as Outcome;

/// Resolves a shape-level handler row for `Shape` and attaches `Dispatch`.
pub(super) fn Fn(
	Shape:&str,

	Dispatch:Option<&'static Dispatch_Row>,
) -> Outcome {
	match HANDLERS.iter().find(|Row| Row.Shape == Shape) {
		Some(Row) => Outcome::Handler { Handler:Row, Dispatch },

		None => Outcome::Discard("Missing_Handler"),
	}
}

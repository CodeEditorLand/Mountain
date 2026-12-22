//! # LibraryMountain::RPC::Dispatch: generated RPC surface classification
//!
//! ## Contract
//!
//! - `Outcome`: result of classifying one RPC surface against the generated
//!   tables: `Handler { Handler, Dispatch }` (a shape handler row serves the
//!   surface, plus the method dispatch row when present), `Gap` (an explicit
//!   generated gap row) or `Discard` (no generated row matches; carries the
//!   reason).
//! - `Resolve(<Surface>) -> Outcome`: splits the surface with
//!   `Hosted::ExtHostRPC::Split::Fn`, returns `Gap` for a shape with an
//!   explicit gap row, resolves an exact `MainThread*Shape` method through
//!   `Find_Dispatch`, resolves a known `$method` through `METHODS`, resolves a
//!   shape surface through `HANDLERS`, and returns `Discard` for malformed or
//!   unknown surfaces.
//! - `Resolve_Method(<Shape>, <Method>) -> Outcome`: same classification for a
//!   shape/method pair, resolving dispatch rows through `Dispatch_Method`.
//! - `MUST NOT` duplicate the generated table join: splitting is delegated to
//!   `Hosted::ExtHostRPC` and every row comes from `Generated::RPC`.
//!
//! ## Limits
//!
//! - Classification only: it executes no handler and builds no payload.
//! - Gap rows win over handler rows for their shape, so the explicit gap shapes
//!   never resolve as `Handler`.
//! - Only compiled with `Water_Generated`; the module is absent otherwise.

use Hosted::ExtHostRPC::Split::Fn as Split;

use crate::Generated::RPC::{
	Dispatch as Dispatch_Row,
	Dispatch_Method,
	Find_Dispatch,
	GAPS,
	Gap,
	HANDLERS,
	Handler,
	METHODS,
};

/// Result of classifying one RPC surface against the generated tables.
#[derive(Clone, Copy, Debug)]
pub enum Outcome {

	/// A generated handler row serves the surface.
	Handler {
		/// Shape-level handler row from `HANDLERS`.
		Handler:&'static Handler,

		/// Method-level dispatch row from `DISPATCH`, when present.
		Dispatch:Option<&'static Dispatch_Row>,
	},

	/// The surface belongs to a shape with an explicit generated gap row.
	Gap(&'static Gap),

	/// No generated row matches; the caller discards with this reason.
	Discard(&'static str),
}

/// Resolves a shape-level handler row for `Shape` and attaches `Dispatch`.
fn Resolve_Handler(
	Shape:&str,

	Dispatch:Option<&'static Dispatch_Row>,
) -> Outcome {

	match HANDLERS.iter().find(|Row| Row.Shape == Shape) {
		Some(Row) => Outcome::Handler { Handler:Row, Dispatch },

		None => Outcome::Discard("Missing_Handler"),
	}
}

/// Classifies an exact `ExtHostRPC/<Shape>` or
/// `ExtHostRPC/<Shape>/$<method>` surface.
pub fn Resolve(Surface:&str) -> Outcome {

	let Some((Shape, Method)) = Split(Surface) else {
		return Outcome::Discard("Malformed_Surface");
	};

	if let Some(Row) = GAPS.iter().find(|Row| Row.Shape == Shape.as_str()) {
		return Outcome::Gap(Row);
	}

	if let Some(Method) = Method {
		if let Some(Dispatch) = Find_Dispatch(Surface) {
			return Resolve_Handler(&Shape, Some(Dispatch));
		}

		if METHODS.iter().any(|Row| {
			Row.Shape == Shape.as_str() && Row.Method == Method.as_str()
		}) {
			return Resolve_Handler(&Shape, None);
		}

		return Outcome::Discard("Unknown_Method");
	}

	if HANDLERS.iter().any(|Row| Row.Surface == Surface) {
		return Resolve_Handler(&Shape, None);
	}

	Outcome::Discard("Unknown_Surface")
}

/// Classifies a `MainThread*Shape` or `ExtHost*Shape` method pair.
pub fn Resolve_Method(Shape:&str, Method:&str) -> Outcome {

	if let Some(Row) = GAPS.iter().find(|Row| Row.Shape == Shape) {
		return Outcome::Gap(Row);
	}

	if let Some(Dispatch) = Dispatch_Method(Shape, Method) {
		return Resolve_Handler(Shape, Some(Dispatch));
	}

	if METHODS.iter().any(|Row| Row.Shape == Shape && Row.Method == Method) {
		return Resolve_Handler(Shape, None);
	}

	Outcome::Discard("Unknown_Method")
}

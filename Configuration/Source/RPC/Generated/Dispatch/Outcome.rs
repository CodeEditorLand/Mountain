//! # LibraryMountain::RPC::Generated::Dispatch::Outcome: classification result

use crate::Generated::RPC::{Dispatch as Dispatch_Row, Gap, Handler};

/// Result of classifying one RPC surface against the generated tables.
#[derive(Clone, Copy, Debug)]
pub enum DispatchOutcomeEnum {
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

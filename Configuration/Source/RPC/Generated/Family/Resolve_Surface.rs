//! # LibraryMountain::RPC::Generated::Family::Resolve_Surface: classify and render a shape surface

use crate::RPC::Dispatch::{
	Outcome::DispatchOutcomeEnum as Outcome,
	Resolve::Fn as Dispatch_Resolve,
};

/// Classifies a shape-level `ExtHostRPC/<Shape>` surface and renders JSON.
pub fn Fn(Surface:&str) -> String {
	(match Dispatch_Resolve(Surface) {
		Outcome::Handler { Handler, Dispatch } => {
			serde_json::json!({
				"dispatch":Dispatch.is_some(),
				"dispatchSurface":Dispatch.map(|Row| Row.Surface).unwrap_or(""),
				"handlerSurface":Handler.Surface,
				"match":Handler.Match,
				"method":Dispatch.map(|Row| Row.Method).unwrap_or(""),
				"outcome":"Handler",
				"provider":Handler.Provider,
				"shape":Handler.Shape,
				"state":Handler.State,
				"surface":Surface,
				"tile":Handler.Tile,
			})
		},

		Outcome::Gap(Gap) => {
			serde_json::json!({
				"outcome":"Gap",
				"reason":Gap.Reason,
				"shape":Gap.Shape,
				"surface":Surface,
			})
		},

		Outcome::Discard(Reason) => {
			serde_json::json!({
				"outcome":"Discard",
				"reason":Reason,
				"surface":Surface,
			})
		},
	})
	.to_string()
}

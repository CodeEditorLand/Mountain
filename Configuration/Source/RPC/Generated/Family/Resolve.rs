//! # LibraryMountain::RPC::Generated::Family::Resolve: classify and render a method surface

use crate::RPC::Dispatch::{
	Outcome::DispatchOutcomeEnum as Outcome,
	Resolve_Method::Fn as Resolve_Method,
};

/// Classifies `(Shape, Method)` and renders the outcome as JSON.
pub fn Fn(Shape:&str, Method:&str) -> String {
	let Surface = format!("{}{}/{}", super::PREFIX::Const, Shape, Method);

	(match Resolve_Method(Shape, Method) {
		Outcome::Handler { Handler, Dispatch } => {
			serde_json::json!({
				"dispatch":Dispatch.is_some(),
				"dispatchSurface":Dispatch.map(|Row| Row.Surface).unwrap_or(""),
				"handlerSurface":Handler.Surface,
				"match":Handler.Match,
				"method":Method,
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

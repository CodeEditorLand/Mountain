//! # Mountain::RPC::Family: the generic `ExtHostRPC/<Shape>/$method` tile
//!
//! ## Contract
//!
//! - `PREFIX`: `"ExtHostRPC/"`, the surface family prefix.
//! - `Split(Surface) -> Option<(&str, &str)>`: splits
//!   `ExtHostRPC/<Shape>/$<method>` into `(<Shape>, "$<method>")`; `None` for
//!   any other surface shape.
//! - `Resolve(Shape, Method) -> String`: classifies the pair through
//!   `RPC::Dispatch::Resolve_Method` and renders the outcome as JSON (`surface`
//!   = `ExtHostRPC/<Shape>/<Method>`, `handlerSurface` = shape handler surface,
//!   `tile`, `match`, `provider`, `state`, `dispatch`, `dispatchSurface`, or
//!   `Gap`/`Discard` with their reason).
//! - `Resolve_Surface(Surface) -> String`: classifies a shape-level
//!   `ExtHostRPC/<Shape>` surface through `RPC::Dispatch::Resolve` and renders
//!   the same JSON shape (`method` empty).
//! - `Handle(Surface, Args) -> Result<String, String>`: validates `Args` as
//!   JSON, returns `Resolve(Shape, Method)` for a method surface,
//!   `Resolve_Surface(Surface)` for a shape surface, and refuses any other
//!   surface with `Not_RPC_Surface:`; non-JSON `Args` refuses with
//!   `Invalid_Args:`.
//! - `MUST` delegate classification to `RPC::Dispatch::Resolve_Method`; the
//!   generated tables stay the single owner of the outcome.
//!
//! ## Limits
//!
//! - Pure classification only: executes no handler and builds no payload.
//! - Only compiled with `Water_Generated` (generated tables and
//!   `RPC::Dispatch`).

use crate::RPC::Dispatch::{
	Outcome,
	Resolve as Dispatch_Resolve,
	Resolve_Method,
};

/// Surface family prefix.
pub const PREFIX:&str = "ExtHostRPC/";

/// Borrowed Mountain source rows for this tile family (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/RPC/Dispatch.rs:75 Resolve(Surface) classifies ExtHostRPC shape and method surfaces",

	"Configuration/Generated/RPC.rs:1 generated HANDLERS/METHODS/DISPATCH/GAPS tables (172 shapes, 1037 methods, 565 dispatch rows)",
];

/// Splits `ExtHostRPC/<Shape>/$<method>` into `(<Shape>, "$<method>")`.
pub fn Split(Surface:&str) -> Option<(&str, &str)> {

	let Rest = Surface.strip_prefix(PREFIX)?;

	let (Shape, Method) = Rest.split_once('/')?;

	if Shape.is_empty() || !Method.starts_with('$') || Method.len() <= 1 {
		return None;
	}

	Some((Shape, Method))
}

/// Classifies `(Shape, Method)` and renders the outcome as JSON.
pub fn Resolve(Shape:&str, Method:&str) -> String {

	let Surface = format!("{}{}/{}", PREFIX, Shape, Method);

	let Body = match Resolve_Method(Shape, Method) {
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
	};

	Body.to_string()
}

/// Classifies a shape-level `ExtHostRPC/<Shape>` surface and renders JSON.
pub fn Resolve_Surface(Surface:&str) -> String {

	let Body = match Dispatch_Resolve(Surface) {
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
	};

	Body.to_string()
}

/// Handles any `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>` surface.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args` and `Not_RPC_Surface:` when
/// `Surface` is not an `ExtHostRPC/...` surface.
pub fn Handle(Surface:&str, Args:&str) -> Result<String, String> {

	serde_json::from_str::<serde_json::Value>(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	if let Some((Shape, Method)) = Split(Surface) {
		return Ok(Resolve(Shape, Method));
	}

	if Surface.starts_with(PREFIX) && Surface.len() > PREFIX.len() {
		return Ok(Resolve_Surface(Surface));
	}

	Err(format!("Not_RPC_Surface:{}", Surface))
}

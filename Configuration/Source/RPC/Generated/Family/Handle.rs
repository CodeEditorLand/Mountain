//! # LibraryMountain::RPC::Generated::Family::Handle: handle a family surface
//!
//! ## Contract
//!
//! - `Fn(Surface, Args) -> Result<String, String>`: validates `Args` as JSON,
//!   returns `Resolve::Fn(Shape, Method)` for a method surface,
//!   `Resolve_Surface::Fn(Surface)` for a shape surface, and refuses any other
//!   surface with `Not_RPC_Surface:`; non-JSON `Args` refuses with
//!   `Invalid_Args:`.
//!
//! ## Limits
//!
//! - Pure classification only: executes no handler and builds no payload.

/// Handles any `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>` surface.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args` and `Not_RPC_Surface:` when
/// `Surface` is not an `ExtHostRPC/...` surface.
pub fn Fn(Surface:&str, Args:&str) -> Result<String, String> {
	serde_json::from_str::<serde_json::Value>(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	if let Some((Shape, Method)) = super::Split::Fn(Surface) {
		return Ok(super::Resolve::Fn(Shape, Method));
	}

	if Surface.starts_with(super::PREFIX::Const)
		&& Surface.len() > super::PREFIX::Const.len()
	{
		return Ok(super::Resolve_Surface::Fn(Surface));
	}

	Err(format!("Not_RPC_Surface:{}", Surface))
}

//! # ExtHostRPC::MainThreadCommandsShape::executeCommand::ImplSurface: `Surface` implementation for `Struct`
//!
//! ## Contract
//!
//! - `Surface::Handle(Args)`: delegates to `Resolve::Fn(Args)`; `Args` is not
//!   read because the decision comes from the generated tables.
//!
//! ## Limits
//!
//! - Compiled only under `Surface_Generated`.

#[cfg(feature = "Surface_Generated")]
impl crate::Surface::Projection::Contract::Surface for super::executeCommand {
	const TILE: &'static str = super::Contract::TILE::Const;

	const SURFACE: &'static str = super::Contract::SURFACE::Const;

	fn Handle(&self, Args: &str) -> Result<String, String> {
		super::Resolve::Fn(Args)
	}
}

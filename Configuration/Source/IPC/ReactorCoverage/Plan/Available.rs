//! # LibraryMountain::IPC::ReactorCoverage::Plan::Available: compiled implementation ids
//!
//! ## Contract
//!
//! - `Fn()` MUST return `"alias"` and `"delegate"` always.
//! - `Fn()` MUST include `"native:reactor-commands"` only when the
//!   `ReactorCommands` feature is compiled.
//! - `Fn()` MUST include `"native:generated-rpc"` only when the
//!   `Surface_Generated` feature is compiled.
//! - `Fn()` MUST NOT include `"native"`, `"generic"`, `"native:dispatch"` or
//!   `"native:predicate"`.
//!
//! ## Limits
//!
//! - Compile-time capability list only; runtime connection state is checked by
//!   `Dispatch::Delegate`.

/// The implementation ids available in this build.
pub fn Fn() -> Vec<&'static str> {

	let mut available = vec!["alias", "delegate"];

	#[cfg(feature = "ReactorCommands")]
	{
		available.push("native:reactor-commands");
	}

	#[cfg(feature = "Surface_Generated")]
	{
		available.push("native:generated-rpc");
	}

	available
}

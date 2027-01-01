//! # Gate::Tier: the baked shim level
//!
//! ## Contract
//!
//! - `Const: &str`: the `TierShim` value baked by the build script: `None`,
//!   `Proxy`, `Replace`, `Own` or `Preempt`.
//! - `MUST` be resolved at compile time, so a build cannot behave differently
//!   from the tier it declared.
//! - A build that did not set `TierShim` falls back to the resolved default
//!   `None` (mechanism: `option_env!`).
//!
//! ## Limits
//!
//! - Does not validate the value against the five tier names; a misspelled
//!   value is still baked.

/// The shim tier as the build script baked it through `env!("TierShim")`.
pub(crate) const Const: &str = match option_env!("TierShim") {
	Some(Value) => Value,

	None => "None",
};

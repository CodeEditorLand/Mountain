//! # Track::Model::Step: one dispatcher step, as written

//! ## Contract
//!
//! - `ModelStepRow`: one dispatcher step - the domain's module `Name` and
//!   `Declining`, whether the dispatcher invokes it with `TryDeclining!`
//!   instead of `Try!`.
//! - `MUST` keep `Declining` beside `Name`: `Try!` means "you claimed it, so
//!   you must answer" and `TryDeclining!` means "you may hand it on", and the
//!   derivation checks the flag against the module's own `DECLINING`
//!   declaration (mechanism: `Derive` matches on `(Step.Declining, Declares)`).
//! - `MUST` preserve step order: the sequence is a list, not a set, because
//!   precedence is the semantics (mechanism: `Order` returns
//!   `Vec<Step::ModelStepRow>` in source order).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Order` fills the steps from the
//!   dispatcher and `Derive` compares the flag with the module.

/// One dispatcher step, `Try!` or `TryDeclining!`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelStepRow {
	/// The domain's module name.
	pub Name: String,

	/// Whether `None` from this domain means "not mine" rather than "claimed
	/// but unimplemented".
	pub Declining: bool,
}

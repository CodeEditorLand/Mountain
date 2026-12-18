//! # Track::Step: one dispatcher step, as written
//!
//! ## What this is
//!
//! A domain's module name and whether the dispatcher invokes it with
//! `TryDeclining!` instead of `Try!`.
//!
//! ## Why it exists
//!
//! The two macros are the two conventions, and the convention is part of the
//! step: `Try!` means "you claimed it, so you must answer", `TryDeclining!`
//! means "you may hand it on". Recording the convention beside the name is what
//! lets the derivation check it against the module's own declaration.
//!
//! ## What it refuses
//!
//! - A set: the order is a list, because precedence is the semantics.

/// One step in the `Try!` sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The domain's module name.
	pub Name:String,

	/// Whether `None` from this domain means "not mine" rather than "claimed
	/// but unimplemented".
	pub Declining:bool,
}

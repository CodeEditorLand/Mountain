//! # Mountain::Track::Predicate: the closed grammar a domain's `Matches` can state
//!
//! ## Contract
//!
//! - `Enum`: recursive predicate form with `Exact`, `Prefix`, `Suffix`, `All`,
//!   `Any`, `Not` and `Unsupported`; emitted by `Lower::Track` from the
//!   dispatcher's own source.
//! - `MUST` keep `All` and `Any` structure; they accept different sets.
//! - `MUST NOT` add a default accepting variant; an unreadable condition is
//!   represented as `Unsupported`.
//!
//! ## Limits
//!
//! - Does not classify arbitrary conditions; they stay `Unsupported` with their
//!   source text.
//!
//! Because: `LanguageFeatures` claims methods that start with `register_` and
//! end with `_provider`, which a flat list of exact names cannot state.

/// One form a domain's `Matches` accepts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	/// One exact method name.
	Exact(String),

	/// Every method starting with this text.
	Prefix(String),

	/// Every method ending with this text.
	Suffix(String),

	/// Every form must hold.
	All(Vec<Enum>),

	/// At least one form must hold.
	Any(Vec<Enum>),

	/// The form must not hold.
	Not(Box<Enum>),

	/// A condition this vocabulary does not classify, with its source text.
	Unsupported(String),
}

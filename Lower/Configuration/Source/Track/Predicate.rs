//! # Track::Predicate: the closed grammar a domain's `Matches` can state
//!
//! ## Contract
//!
//! - `Enum`: the recursive form of one domain's claim - `Exact`, `Prefix`,
//!   `Suffix`, `All`, `Any`, `Not`, or `Unsupported` with the source text of a
//!   condition this vocabulary does not classify.
//! - `MUST` keep `All` and `Any` structure, because `(A && B)` and `(A || B)`
//!   accept different sets (mechanism: recursive `Vec<Enum>`).
//! - `MUST NOT` offer an accepting default: there is no empty variant, and
//!   `Unsupported` evaluates to `Unknown` (mechanism: the variants and
//!   `Evaluate`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Forms` produces the form, and
//!   `Evaluate` and `Enumeration` interpret it.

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

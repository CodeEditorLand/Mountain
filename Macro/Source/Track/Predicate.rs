//! # Track::Predicate: the closed grammar a domain's `Matches` can state
//!
//! ## What this is
//!
//! The recursive form of one Track domain's claim: an exact method, a prefix, a
//! suffix, a conjunction, a disjunction, a negation, or a condition this
//! vocabulary does not classify.
//!
//! ## Why it exists
//!
//! `LanguageFeatures` claims every method that starts with `register_` *and*
//! ends with `_provider`. A flat list of exact names cannot state that, and a
//! reader that records it as "other" and then treats "other" as "accepts
//! nothing" manufactures a false finding: the domain is reported as claiming
//! nothing while it claims a whole namespace. A recursive form states the claim
//! and lets the evaluation refuse to answer for a condition it could not read.
//!
//! ## What it refuses
//!
//! - A flattened conjunction: `All` and `Any` keep their structure, because `(A
//!   && B)` and `(A || B)` accept different sets.
//! - A default form: there is no "empty" variant, so a reader cannot record a
//!   predicate it did not understand as an accepting one.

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

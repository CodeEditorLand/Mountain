//! # Protocol::Delegation::Delegate: one method of the Cocoon service

//! ## Contract
//!
//! - `DelegationDelegate`: one Cocoon service method record: `Name`, `Request`,
//!   `Response`, `Kind` (`Uniform`, `Dispatcher` or `Special`) and `Call`.
//! - `MUST` carry the call expression as written, with token spacing
//!   normalised, so a generator can read which handler it delegates to.
//!
//! ## Limits
//!
//! - Holds only the record type: it does not parse or classify service methods,
//!   and `Kind` is a plain `String`, so invalid values are not rejected here.
//! - The closed set of `Kind` values is documented by
//!   `Protocol::Delegation::Service`, not enforced by the type.

/// One method of the Cocoon service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelegationDelegate {
	/// The method name.
	pub Name: String,

	/// The request type it is declared with.
	pub Request: String,

	/// The response type it is declared with.
	pub Response: String,

	/// `Uniform`, `Dispatcher` or `Special`.
	pub Kind: String,

	/// The call the body makes, as written, with token spacing normalised.
	///
	/// A generator needs the expression, not only its shape: the shape says
	/// "this is a plain delegation", the call says *which* handler it
	/// delegates to.
	pub Call: String,
}

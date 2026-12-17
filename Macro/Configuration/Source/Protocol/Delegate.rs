//! # Protocol::Delegate: one method of the Cocoon service
//!
//! ## What this is
//!
//! A method's name, the request and response types it is declared with, and
//! which of the three delegation shapes its body is.
//!
//! ## Why it exists
//!
//! The service implementation is a hundred and nineteen methods and almost all
//! of them are the same six lines: take the request, unwrap it, hand it to a
//! `::Fn`, await. The split between "the same six lines", "the streaming
//! dispatchers" and "the one that does something else" is the whole of what a
//! generator would need, and nothing in the tree states it.
//!
//! ## What it refuses
//!
//! - A guessed shape: a body that is not one of the two known forms is
//!   `Special`, never assumed to be uniform.
//! - A hidden method: every method of the impl is recorded.

/// One method of the Cocoon service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The method name.
	pub Name:String,

	/// The request type it is declared with.
	pub Request:String,

	/// The response type it is declared with.
	pub Response:String,

	/// `Uniform`, `Dispatcher` or `Special`.
	pub Kind:String,

	/// The call the body makes, as written, with token spacing normalised.
	///
	/// A generator needs the expression, not only its shape: the shape says
	/// "this is a plain delegation", the call says *which* handler it
	/// delegates to.
	pub Call:String,
}

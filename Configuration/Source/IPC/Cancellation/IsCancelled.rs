//! # LibraryMountain::IPC::Cancellation::IsCancelled: token flag read
//!
//! ## Contract
//!
//! - `Fn(Token) -> bool`: true when the gate's `Hosted::Time::Scope::Scope` handle has
//!   been cancelled - the dispatch task's first boundary check.
//!
//! ## Limits
//!
//! - `None` answers `false`.

/// True when the gate's scope handle has been cancelled - the dispatch
/// task's first boundary check.
pub fn Fn(Token: &Option<Cancellation>) -> bool {
	Token.as_ref().map(|Token| Token.Is_Cancelled()).unwrap_or(false)
}

use Hosted::Time::Scope::Scope as Cancellation;

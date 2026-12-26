//! # LibraryMountain::IPC::Cancellation::IsCancelled: token flag read
//!
//! ## Contract
//!
//! - `Fn(Token) -> bool`: true when the gate's token has been flipped - the
//!   dispatch task's first boundary check.
//!
//! ## Limits
//!
//! - `None` answers `false`.

/// True when the gate's token has been flipped - the dispatch task's first
/// boundary check.
pub fn Fn(Token:&Option<Arc<AtomicBool>>) -> bool {

	Token.as_ref().map(|Token| Token.load(Ordering::Acquire)).unwrap_or(false)
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

//! # LibraryMountain::RPC::CocoonService::TreeView::ViewIDHandle: hashes a view ID
//!
//! ## Contract
//!
//! - `Fn(<ViewIdentifier>) -> u32`: returns the wrapping x31 fold of the UTF-8
//!   bytes, the same handle `RegisterTreeViewProvider::Fn` registers.
//! - `MUST` compute the same value for the same input as
//!   `RegisterTreeViewProvider` (mechanism: identical fold expression).
//!
//! ## Limits
//!
//! - Does not guard against hash collisions: distinct view IDs may map to the
//!   same handle.
//! - Is not cryptographic and does not persist anything.
/// Returns the x31 hash of `ViewIdentifier` used as the provider handle.
pub fn Fn(ViewIdentifier:&str) -> u32 {

	ViewIdentifier
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32))
}

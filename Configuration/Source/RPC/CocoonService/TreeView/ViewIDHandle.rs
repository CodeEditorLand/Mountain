//! # Mountain::RPC::CocoonService::TreeView::ViewIDHandle
//!
//! ## What this is
//!
//! Hashes a `viewID` string into the same `u32` that
//! `RegisterTreeViewProvider::Fn` uses as a registration handle (FNV-style
//! ×31 fold), so `GetTreeChildren::Fn` can look up the provider without the
//! handle crossing the wire.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure hash; collisions are the caller's concern.
pub fn Fn(ViewIdentifier:&str) -> u32 {
	ViewIdentifier
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32))
}

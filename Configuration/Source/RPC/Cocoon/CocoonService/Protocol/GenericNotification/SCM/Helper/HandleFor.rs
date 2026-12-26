//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::HandleFor: provider handle derivation

/// Derives a stable `u32` provider handle from an identifier using the same
/// wrapping x31 byte fold as the active SCM handlers.
pub(in super::super) fn Fn(Identifier:&str) -> u32 {

	Identifier
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, Byte| Acc.wrapping_mul(31).wrapping_add(*Byte as u32))
}

//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Provider::ProviderHandleOf: stable provider handle
//!
//! ## Contract
//!
//! - `Fn(&str) -> u32`: maps a string provider id from the extension host to a
//!   stable handle. Numeric ids are used verbatim; non-numeric ids hash into
//!   the high half so they never collide with the sequentially minted handles
//!   starting at 1.
//!
//! ## Limits
//!
//! - Does not validate the provider id; callers reject an empty id before
//!   calling.

/// Stable handle for a string provider id from the extension host. Numeric
/// ids are used verbatim; non-numeric ids hash into the high half so they
/// never collide with the sequentially minted handles starting at 1.
pub(crate) fn Fn(ProviderID: &str) -> u32 {
	if let Ok(Numeric) = ProviderID.parse::<u32>() {
		if Numeric != 0 {
			return Numeric;
		}
	}

	let mut Hash: u32 = 2_166_136_261;

	for Byte in ProviderID.bytes() {
		Hash ^= u32::from(Byte);

		Hash = Hash.wrapping_mul(16_777_619);
	}

	0x8000_0000 | (Hash & 0x7FFF_FFFF)
}

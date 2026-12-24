//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::Hmac_Sha256: HMAC-SHA256 over a byte slice
//!

/// HMAC-SHA256 over `Value` with `Key` (RFC 2104, SHA-256 block size 64).
pub(super) fn Fn(Key:&[u8], Value:&[u8]) -> [u8; 32] {
	let KeyBlock = if Key.len() > 64 {
		let Digest = Sha256::digest(Key);

		let mut Block = [0u8; 64];

		Block[..32].copy_from_slice(&Digest);

		Block
	} else {
		let mut Block = [0u8; 64];

		Block[..Key.len()].copy_from_slice(Key);

		Block
	};

	let mut InnerPad = [0x36u8; 64];

	let mut OuterPad = [0x5Cu8; 64];

	for Index in 0..64 {
		InnerPad[Index] ^= KeyBlock[Index];

		OuterPad[Index] ^= KeyBlock[Index];
	}

	let mut Inner = Sha256::new();

	Inner.update(InnerPad);

	Inner.update(Value);

	let Inner_Hash = Inner.finalize();

	let mut Outer = Sha256::new();

	Outer.update(OuterPad);

	Outer.update(Inner_Hash);

	let mut Out = [0u8; 32];

	Out.copy_from_slice(&Outer.finalize());

	Out
}

use sha2::{Digest, Sha256};

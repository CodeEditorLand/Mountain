//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::Test::Sign_And_Validate_Use_Hmac_Sha256: HMAC signing test
//!

use base64::{Engine as _, engine::general_purpose::STANDARD};

use super::super::{New_Message_With, Sign_With, Validate_With};

#[test]
fn Sign_And_Validate_Use_Hmac_Sha256() {
	let Key = b"test-signing-key";

	let Signature = Sign_With(Key, "hello");

	assert!(Validate_With(Key, "hello", &Signature));

	assert!(Validate_With(Key, &Signature, "hello"));

	assert!(!Validate_With(Key, "hello", "not-a-signature"));

	assert!(!Validate_With(Key, "other", &Signature));

	// RFC 4231 test case 2 (key "Jefe", data "what do ya want for
	// nothing?") pins the HMAC construction.
	let Rfc = Sign_With(b"Jefe", "what do ya want for nothing?");

	assert_eq!(
		Rfc,
		STANDARD.encode([
			0x5B, 0xDC, 0xC1, 0x46, 0xBF, 0x60, 0x75, 0x4E, 0x6A, 0x04,
			0x24, 0x26, 0x08, 0x95, 0x75, 0xC7, 0x5A, 0x00, 0x3F, 0x08,
			0x9D, 0x27, 0x39, 0x83, 0x9D, 0xEC, 0x58, 0xB9, 0x64, 0xEC,
			0x38, 0x43,
		])
	);

	assert_eq!(New_Message_With("value", "abc123"), "value:abc123");
}

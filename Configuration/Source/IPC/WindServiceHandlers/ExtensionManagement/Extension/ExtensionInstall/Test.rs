//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Test: install helper tests
//!

/// Signature requests are recognised from either flag or a non-empty
/// signature field.
#[test]
fn recognises_signature_verification_requests() {
	assert!(!Requests_Signature_Verification(&[]));

	assert!(!Requests_Signature_Verification(&[json!({})]));

	assert!(Requests_Signature_Verification(&[json!({
		"verifySignature": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"signatureVerification": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"signature": "abc"
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"signature": { "algorithm": "rsa" }
	})]));

	assert!(!Requests_Signature_Verification(&[json!({
		"signature": "  "
	})]));

	assert!(!Requests_Signature_Verification(&[json!({
		"signature": {}
	})]));
}

use serde_json::json;

use super::Requests_Signature_Verification::Fn as Requests_Signature_Verification;

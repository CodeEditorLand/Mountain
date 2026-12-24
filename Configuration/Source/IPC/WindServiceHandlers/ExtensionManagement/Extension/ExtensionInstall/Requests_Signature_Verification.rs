//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Requests_Signature_Verification: detect a signature request
//!

use serde_json::Value;

/// Whether the install argument object asks for VSIX signature verification.
pub(super) fn Fn(Args:&[Value]) -> bool {
	let Some(First) = Args.first() else {
		return false;
	};

	for Key in ["verifySignature", "signatureVerification"] {
		if First.get(Key).and_then(Value::as_bool) == Some(true) {
			return true;
		}
	}

	match First.get("signature") {
		Some(Value::String(Text)) => !Text.trim().is_empty(),

		Some(Value::Object(Fields)) => !Fields.is_empty(),

		_ => false,
	}
}

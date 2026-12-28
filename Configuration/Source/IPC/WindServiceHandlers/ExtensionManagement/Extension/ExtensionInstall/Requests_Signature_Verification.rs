//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Requests_Signature_Verification: detect a signature request

/// Whether the install arguments ask for VSIX signature verification.
///
/// Recognises `verifySignature`, `signatureVerification`, `requireTrusted` and
/// `requireSignature` (camelCase or PascalCase) in `Args[0]` or the options
/// object `Args[1]`, plus the legacy non-empty `signature` field in `Args[0]`.
/// Supplying a non-null `signatureArchivePath`/`signatureArchive` field (any
/// casing variant) also counts as a request so a malformed or blank archive
/// path cannot silently skip verification.
pub(super) fn Fn(Args:&[Value]) -> bool {

	for Arg in Args.iter().take(2) {
		let Some(Fields) = Arg.as_object() else {
			continue;
		};

		for Key in [
			"verifySignature",

			"VerifySignature",

			"signatureVerification",

			"SignatureVerification",

			"requireTrusted",

			"RequireTrusted",

			"requireSignature",

			"RequireSignature",
		] {
			if Fields.get(Key).and_then(Value::as_bool) == Some(true) {
				return true;
			}
		}

		for Key in [
			"signatureArchivePath",

			"SignatureArchivePath",

			"signatureArchive",

			"SignatureArchive",
		] {
			if Fields.get(Key).is_some_and(|Value| !Value.is_null()) {
				return true;
			}
		}
	}

	let Some(First) = Args.first() else {
		return false;
	};

	match First.get("signature") {
		Some(Value::String(Text)) => !Text.trim().is_empty(),

		Some(Value::Object(Fields)) => !Fields.is_empty(),

		_ => false,
	}
}

use serde_json::Value;

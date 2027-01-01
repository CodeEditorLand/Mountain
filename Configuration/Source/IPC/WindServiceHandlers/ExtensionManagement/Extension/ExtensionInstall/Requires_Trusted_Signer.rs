//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Requires_Trusted_Signer: detect a strict trusted-signer request

/// Whether the install arguments ask for a trusted signer: `requireTrusted`
/// true (camelCase or PascalCase) in `Args[0]` or the options object `Args[1]`.
///
/// `requireSignature` is not a trust request: it requires a verified
/// signature (integrity), which `Verify_Signature_Archive::Fn` provides.
/// `requireTrusted` selects `Verify_Signature_Archive::Require_Trusted::Fn`,
/// which accepts an integrity-only report only when the signer certificate is
/// valid and its SHA-256 matches a configured pin (`TrustedAnchor`); otherwise
/// it refuses with `SignatureUntrusted`.
pub(super) fn Fn(Args:&[Value]) -> bool {

	for Arg in Args.iter().take(2) {
		let Some(Fields) = Arg.as_object() else {
			continue;
		};

		for Key in ["requireTrusted", "RequireTrusted"] {
			if Fields.get(Key).and_then(Value::as_bool) == Some(true) {
				return true;
			}
		}
	}

	false
}

use serde_json::Value;

//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Signature_Plan: decide which VSIX signature check an install request asks for

/// The signature check an `extensions:install` request selects.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Plan {
	/// Neither a signature flag nor a signature archive was supplied: keep
	/// the existing install behaviour without a signature check.
	Skip,

	/// Signature verification was requested without a usable detached
	/// archive: run `Verify_Signature::Fn`, which refuses an existing VSIX
	/// with the actionable `SignatureArchiveRequired` error (or
	/// `SourceMissing` for a missing path) instead of silently passing.
	SinglePath,

	/// A detached signature archive was supplied: verify integrity with
	/// `Verify_Signature_Archive::Fn`.
	Archive(PathBuf),

	/// A detached signature archive plus `requireTrusted` was supplied:
	/// verify with the strict `Verify_Signature_Archive::Require_Trusted::Fn`.
	RequireTrusted(PathBuf),
}

/// Chooses the signature verification plan for one install request.
///
/// Precedence: a usable archive always triggers verification (even without a
/// `verifySignature` flag); `requireTrusted` upgrades an archive verification
/// to the strict trusted-signer variant; any verification flag without a
/// usable archive keeps the single-path refusal; otherwise the plan is `Skip`.
pub(super) fn Fn(Args:&[Value]) -> Plan {
	let Archive = Signature_Archive_Path::Fn(Args);

	let Requested = Requests_Signature_Verification::Fn(Args);

	let Trusted = Requires_Trusted_Signer::Fn(Args);

	match (Archive, Trusted, Requested) {
		(Some(Path), true, _) => Plan::RequireTrusted(Path),

		(Some(Path), false, _) => Plan::Archive(Path),

		(None, _, true) => Plan::SinglePath,

		(None, _, false) => Plan::Skip,
	}
}

use std::path::PathBuf;

use serde_json::Value;

use super::{
	Requests_Signature_Verification,
	Requires_Trusted_Signer,
	Signature_Archive_Path,
};

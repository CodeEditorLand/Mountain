//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Signature_Error_Message: map signature InstallError variants to actionable IPC error strings

/// Formats a signature-verification `InstallError::Enum` as the `Err(String)`
/// the `extensions:install` handler returns.
///
/// Every signature variant keeps its `Display` detail and adds an actionable
/// hint; no variant is ever turned into a success.
pub(super) fn Fn(Error:&InstallError::Enum) -> String {

	let Detail = Error.to_string();

	let Hint = match Error {
		InstallError::Enum::SignatureArchiveRequired(_) => {
			"supply the detached `.signature.zip` path as `signatureArchivePath` or `signatureArchive` (camelCase or PascalCase) in the install arguments"
		},

		InstallError::Enum::SignatureArchiveInvalid(_) => {
			"the supplied signature archive is not a readable vsce-sign `.signature.zip`; re-download it from the publisher and pass its path as `signatureArchivePath` or `signatureArchive`"
		},

		InstallError::Enum::SignatureManifestMissing(_)

		| InstallError::Enum::SignatureManifestInvalid(_) => {
			"the signature archive's `.signature.manifest` is missing or malformed; re-download the `.signature.zip` produced by `vsce-sign`"
		},

		InstallError::Enum::SignatureMissing(_)

		| InstallError::Enum::SignatureInvalid(_)

		| InstallError::Enum::SignatureUnsupported(_) => {
			"the signature archive's `.signature.p7s` is missing or its CMS signature is invalid or unsupported; re-download the signed VSIX and its `.signature.zip` from the publisher"
		},

		InstallError::Enum::SignaturePackageMismatch(_)

		| InstallError::Enum::SignatureEntryMissing(_)

		| InstallError::Enum::SignatureEntryTampered(_)

		| InstallError::Enum::SignatureEntryUnlisted(_) => {
			"the VSIX bytes do not match the signed manifest; the package was modified, is incomplete, or is not the package this signature archive signs"
		},

		InstallError::Enum::SignatureUntrusted(_) => {
			"the signer certificate is not anchored: `requireTrusted` accepts a signer only when its certificate is valid and its SHA-256 is pinned in `LAND_EXTENSION_TRUST_ANCHOR_SHA256` (comma/semicolon separated 64-hex digests) or in product.json `extensionsGallery.trustedSignerSHA256`; with no pins configured it stays fail-closed. Omit `requireTrusted` (or set it to false) to accept integrity-only verification when a signature archive is supplied"
		},

		InstallError::Enum::SourceMissing(_) => {
			"the VSIX or signature archive path named by the install request does not exist"
		},

		_ => "signature verification failed; the VSIX was not installed",
	};

	format!(
		"extensions:install signature verification refused: {Detail} ({Hint})"
	)
}

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;

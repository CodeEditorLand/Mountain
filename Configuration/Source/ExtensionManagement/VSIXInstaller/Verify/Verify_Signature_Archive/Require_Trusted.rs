//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature_Archive::Require_Trusted: Require_Trusted
//!
//! ## Contract
//!
//! - `Fn(VSIXPath, SignatureArchivePath) -> Result<SignatureReport::Struct,
//!   InstallError::Enum>`: runs `Verify_Signature_Archive::Fn` and accepts the
//!   report only when the signer certificate is inside its validity window and
//!   its SHA-256 (`SignatureReport::CertificateSHA256`) exactly matches one of
//!   the configured pins (`Trusted_Signer_SHA256::Collect`: the
//!   `LAND_EXTENSION_TRUST_ANCHOR_SHA256` environment variable plus the
//!   authored product document's `extensionsGallery.trustedSignerSHA256`). On a
//!   match it answers the report with `Trust::TrustedAnchor`; with no pins
//!   configured, an expired certificate or an unlisted certificate it refuses
//!   with `InstallError::Enum::SignatureUntrusted` naming the signer, the
//!   certificate SHA-256 and the number of configured pins.
//! - `With_Anchors(VSIXPath, SignatureArchivePath, Anchors)` is the same
//!   decision with an explicit pin list, so tests need not mutate the process
//!   environment.
//!
//! ## Limits
//!
//! - A pin trusts exactly the certificate whose DER bytes hash to it: there is
//!   no certificate-chain, revocation, timestamp or Microsoft-root policy. Pins
//!   are operator configuration only and are never fetched from the gallery. An
//!   empty pin list stays fail-closed.

/// Strict signature check against the configured signer-certificate pins.
///
/// # Errors
///
/// Same errors as `Verify_Signature_Archive::Fn`, plus
/// `InstallError::Enum::SignatureUntrusted` whenever the integrity checks pass
/// but the signer certificate is not valid or not one of the configured pins.
pub fn Fn(
	VSIXPath:&Path,

	SignatureArchivePath:&Path,
) -> Result<SignatureReport::Struct, InstallError::Enum> {
	With_Anchors(
		VSIXPath,
		SignatureArchivePath,
		&Trusted_Signer_SHA256::Collect(),
	)
}

/// Strict signature check against an explicit pin list.
///
/// # Errors
///
/// Same as `Fn`.
pub(crate) fn With_Anchors(
	VSIXPath:&Path,

	SignatureArchivePath:&Path,

	Anchors:&[String],
) -> Result<SignatureReport::Struct, InstallError::Enum> {
	let Report = Verify_Signature_Archive::Fn(VSIXPath, SignatureArchivePath)?;

	if Report.SignerCertificateValid
		&& Trusted_Signer_SHA256::Matches(&Report.CertificateSHA256, Anchors)
	{
		return Ok(SignatureReport::Struct {
			Trust:SignatureReport::Trust::TrustedAnchor,

			..Report
		});
	}

	let Reason = match Report.SignerCertificateValid {
		false => {
			format!(
				"signer certificate '{}' (SHA-256 {}) is outside its validity window",
				Report.SignerSubject, Report.CertificateSHA256
			)
		},

		true => {
			format!(
				"signer certificate '{}' (SHA-256 {}) is not in the configured trust-anchor list ({} pin(s) configured)",
				Report.SignerSubject,
				Report.CertificateSHA256,
				Anchors.len()
			)
		},
	};

	Err(InstallError::Enum::SignatureUntrusted(format!(
		"{}: signature integrity verified, but {Reason}; requireTrusted needs the signer certificate's SHA-256 pinned in LAND_EXTENSION_TRUST_ANCHOR_SHA256 or product.json extensionsGallery.trustedSignerSHA256",
		VSIXPath.display()
	)))
}

use std::path::Path;

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::{InstallError, SignatureReport},
	Verify::{Trusted_Signer_SHA256, Verify_Signature_Archive},
};

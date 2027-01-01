//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature_Archive::Require_Trusted: Require_Trusted
//!
//! ## Contract
//!
//! - `Fn(VSIXPath, SignatureArchivePath) ->
//!   Result<SignatureReport::ContractSignatureReport,
//!   InstallError::ContractInstallError>`: runs `Verify_Signature_Archive::Fn`
//!   and accepts the report only when the signer certificate is inside its
//!   validity window and its SHA-256 (`SignatureReport::CertificateSHA256`)
//!   exactly matches one of the configured pins
//!   (`Trusted_Signer_SHA256::Collect`: the
//!   `LAND_EXTENSION_TRUST_ANCHOR_SHA256` environment variable plus the
//!   authored product document's `extensionsGallery.trustedSignerSHA256`). On a
//!   match it answers the report with `Trust::TrustedAnchor` and the
//!   `Evaluation` that `Verify_Signature_Archive::Fn` produced (every
//!   beyond-integrity check stays a `TrustCheck::NotEvaluated` gap: the pin
//!   anchors the leaf certificate only, it does not evaluate a chain,
//!   revocation or timestamp); with no pins configured, an expired certificate
//!   or an unlisted certificate it refuses with
//!   `InstallError::ContractInstallError::SignatureUntrusted` naming the
//!   signer, the certificate SHA-256, the number of configured pins and the
//!   checks that were not evaluated.
//! - `With_Anchors(VSIXPath, SignatureArchivePath, Anchors)` is the same
//!   decision with an explicit pin list, so tests need not mutate the process
//!   environment.
//! - The trust decision is delegated to `Hosted::Authorization::Evaluate`
//!   (`Requirement::TrustedSignature`); the detailed refusal message stays here
//!   so existing `InstallError::SignatureUntrusted` text is unchanged.
//!
//! ## Limits
//!
//! - A pin trusts exactly the certificate whose DER bytes hash to it: there is
//!   no certificate-chain, revocation, timestamp or Microsoft-root policy, and
//!   the report's `Evaluation` says so through its `NotEvaluated` gaps (never
//!   `Passed`). Pins are operator configuration only and are never fetched from
//!   the gallery. An empty pin list stays fail-closed.

/// Strict signature check against the configured signer-certificate pins.
///
/// # Errors
///
/// Same errors as `Verify_Signature_Archive::Fn`, plus
/// `InstallError::ContractInstallError::SignatureUntrusted` whenever the
/// integrity checks pass but the signer certificate is not valid or not one of
/// the configured pins.
pub fn Fn(
	VSIXPath: &Path,

	SignatureArchivePath: &Path,
) -> Result<
	SignatureReport::ContractSignatureReport,
	InstallError::ContractInstallError,
> {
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
	VSIXPath: &Path,

	SignatureArchivePath: &Path,

	Anchors: &[String],
) -> Result<
	SignatureReport::ContractSignatureReport,
	InstallError::ContractInstallError,
> {
	let Report = Verify_Signature_Archive::Fn(VSIXPath, SignatureArchivePath)?;

	// Signature trust is decided by the single authorization evaluator: the
	// report state maps to one `SignatureTrust` value and the evaluator owns
	// the allow/deny rule. Only a valid certificate matching a configured pin
	// is trusted; everything else is refused below with the existing detail.
	let SignatureTrust = if !Report.SignerCertificateValid {
		Hosted::Authorization::SignatureTrust::Untrusted
	} else if Trusted_Signer_SHA256::Matches(&Report.CertificateSHA256, Anchors)
	{
		Hosted::Authorization::SignatureTrust::Trusted
	} else {
		Hosted::Authorization::SignatureTrust::IntegrityVerified
	};

	let Policy =
		Hosted::Authorization::Policy { SignatureTrust, ..Default::default() };

	let Outcome = Hosted::Authorization::Evaluate(
		&[Hosted::Authorization::Requirement::TrustedSignature],
		&Policy,
	);

	if Outcome.Decision.Is_Allowed() {
		return Ok(SignatureReport::ContractSignatureReport {
			Trust: SignatureReport::Trust::TrustedAnchor,

			..Report
		});
	}

	let _ = Outcome.Audit.Record();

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

	// The refusal names what was not evaluated so the reader knows the pin
	// anchors the leaf certificate only; no gap is reported as a pass.
	let Gaps = Report.Evaluation.Gaps();

	let Un_Evaluated = if Gaps.is_empty() {
		String::new()
	} else {
		format!("; not evaluated: {}", Gaps.join(", "))
	};

	Err(InstallError::ContractInstallError::SignatureUntrusted(format!(
		"{}: signature integrity verified, but {Reason}; requireTrusted needs the signer certificate's SHA-256 pinned in LAND_EXTENSION_TRUST_ANCHOR_SHA256 or product.json extensionsGallery.trustedSignerSHA256{Un_Evaluated}",
		VSIXPath.display()
	)))
}

use std::path::Path;

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::{InstallError, SignatureReport},
	Verify::{Trusted_Signer_SHA256, Verify_Signature_Archive},
};

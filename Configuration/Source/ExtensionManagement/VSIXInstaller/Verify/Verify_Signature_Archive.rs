//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature_Archive: Verify_Signature_Archive
//!
//! ## Contract
//!
//! - `Fn(<VSIXPath>, <SignatureArchivePath>) ->
//!   Result<SignatureReport::ContractSignatureReport,
//!   InstallError::ContractInstallError>`: verifies a signed VSIX using the
//!   detached `.signature.zip` archive Microsoft's `vsce-sign` produces. The
//!   archive must hold `.signature.manifest` and `.signature.p7s` at its root.
//!   Steps, in order:
//!   1. open the archive (zip, at most 16 entries) and read both entries with
//!      size caps (32 MiB manifest, 4 MiB signature);
//!   2. verify the CMS/PKCS#7 signature over the manifest bytes against an
//!      embedded X.509 certificate (`Cms_SignedData::Fn`);
//!   3. parse the manifest (`Signature_Manifest::Fn`);
//!   4. check the package size/SHA-256, every listed entry's size/SHA-256 and
//!      full entry coverage (`Signature_Package::Fn`).
//!   Returns the signer subject/issuer, certificate validity flag, manifest
//!   and package SHA-256 hex, verified entry count,
//! `Trust::IntegrityOnlyUntrusted`   and a `TrustEvaluation` that records every
//! check beyond integrity as a   `TrustCheck::NotEvaluated` gap: the chain is
//! `NoRootData` (chain material   is embedded: the signer is self-issued or the
//! SignedData embeds a   certificate whose subject names the signer's issuer,
//! but no trust store is   modelled to anchor it) or `ChainUnavailable` (no
//! such issuer certificate   accompanies the signer), revocation and timestamp
//! are `NotModelled`. No   gap is ever reported as a pass.
//! - `Require_Trusted::Fn`: the strict variant that accepts the report only
//!   when the signer certificate's SHA-256 matches an operator-configured pin
//!   (`Trusted_Signer_SHA256`) and the certificate is inside its validity
//!   window; otherwise it refuses with `SignatureUntrusted`.
//!
//! ## Limits
//!
//! - No certificate chain, revocation, timestamp or Microsoft root policy is
//!   evaluated; `Fn` always reports `IntegrityOnlyUntrusted` with every
//!   beyond-integrity check recorded as a `TrustCheck::NotEvaluated` gap
//!   (`TrustGap::NoRootData`/`ChainUnavailable` for the chain, `NotModelled`
//!   for revocation and timestamp), and only `Require_Trusted::Fn` upgrades it
//!   to `TrustedAnchor` for an exact configured leaf-certificate pin, which is
//!   a pin over the leaf certificate only (the `Evaluation` stays
//!   `Not_Evaluated()`). Signer identity from `Fn` alone is "whoever owns the
//!   embedded key", not "a trusted publisher".
//! - The signature archive is taken from the caller; `Gallery::API::Download`
//!   now fetches a registry-published archive and calls this owner, but the
//!   archive itself is not matched to a registry-published digest, and trust
//!   still never leaves the integrity-only/operator-pin model above (no
//!   certificate chain, revocation, timestamp or Microsoft root policy).
//! - The whole VSIX is read into memory for hashing (as gallery download
//!   already does); signature archive entries are capped as above.

/// Strict variant that accepts only a trusted signer.
pub mod Require_Trusted;

/// Entry names inside a `vsce-sign` signature archive.
const MANIFEST_ENTRY: &str = ".signature.manifest";

const SIGNATURE_ENTRY: &str = ".signature.p7s";

/// A signature archive holds exactly these two entries; anything larger is
/// refused before reading.
const MAX_SIGNATURE_ARCHIVE_ENTRIES: usize = 16;

const MAX_MANIFEST_BYTES: u64 = 32 * 1024 * 1024;

const MAX_SIGNATURE_BYTES: u64 = 4 * 1024 * 1024;

/// Verifies a signed VSIX against its detached signature archive.
///
/// # Errors
///
/// Returns `SourceMissing` for a missing VSIX or archive path,
/// `SignatureArchiveInvalid` when the archive is not a readable zip or has too
/// many entries, `SignatureManifestMissing`/`SignatureMissing` when the
/// archive lacks `.signature.manifest`/`.signature.p7s`,
/// `SignatureManifestInvalid`/`SignatureInvalid` for oversized or unreadable
/// entries, `SignatureUnsupported` for an unsupported CMS algorithm or
/// multi-signer structure, and the `SignaturePackageMismatch`,
/// `SignatureEntryMissing`, `SignatureEntryTampered`, `SignatureEntryUnlisted`
/// or `ArchiveRead` statuses from the manifest/package checks.
pub fn Fn(
	VSIXPath: &Path,

	SignatureArchivePath: &Path,
) -> Result<
	SignatureReport::ContractSignatureReport,
	InstallError::ContractInstallError,
> {
	if !VSIXPath.exists() {
		return Err(InstallError::ContractInstallError::SourceMissing(
			VSIXPath.to_path_buf(),
		));
	}

	if !SignatureArchivePath.exists() {
		return Err(InstallError::ContractInstallError::SourceMissing(
			SignatureArchivePath.to_path_buf(),
		));
	}

	let mut Archive =
		ZipArchive::new(File::open(SignatureArchivePath).map_err(|Error| {
			InstallError::ContractInstallError::SignatureArchiveInvalid(
				format!("{}: {Error}", SignatureArchivePath.display()),
			)
		})?)
		.map_err(|Error| {
			InstallError::ContractInstallError::SignatureArchiveInvalid(
				format!(
					"{} is not a readable zip: {Error}",
					SignatureArchivePath.display()
				),
			)
		})?;

	if Archive.len() > MAX_SIGNATURE_ARCHIVE_ENTRIES {
		return Err(
			InstallError::ContractInstallError::SignatureArchiveInvalid(
				format!(
					"{} has {} entries (limit {MAX_SIGNATURE_ARCHIVE_ENTRIES})",
					SignatureArchivePath.display(),
					Archive.len()
				),
			),
		);
	}

	let mut ManifestBytes: Vec<u8> = Vec::new();

	{
		let Entry = Archive.by_name(MANIFEST_ENTRY).map_err(|Error| {
			InstallError::ContractInstallError::SignatureManifestMissing(
				format!(
					"{}: {MANIFEST_ENTRY} is missing: {Error}",
					SignatureArchivePath.display()
				),
			)
		})?;

		if Entry.size() > MAX_MANIFEST_BYTES {
			return Err(
				InstallError::ContractInstallError::SignatureManifestInvalid(
					format!(
						"{MANIFEST_ENTRY} is {} bytes (limit {MAX_MANIFEST_BYTES})",
						Entry.size()
					),
				),
			);
		}

		Entry
			.take(MAX_MANIFEST_BYTES + 1)
			.read_to_end(&mut ManifestBytes)
			.map_err(|Error| {
				InstallError::ContractInstallError::SignatureManifestInvalid(
					format!("{MANIFEST_ENTRY} is unreadable: {Error}"),
				)
			})?;
	}

	if ManifestBytes.len() as u64 > MAX_MANIFEST_BYTES {
		return Err(
			InstallError::ContractInstallError::SignatureManifestInvalid(
				format!(
					"{MANIFEST_ENTRY} exceeds the {MAX_MANIFEST_BYTES}-byte limit"
				),
			),
		);
	}

	let mut SignatureBytes: Vec<u8> = Vec::new();

	{
		let Entry = Archive.by_name(SIGNATURE_ENTRY).map_err(|Error| {
			InstallError::ContractInstallError::SignatureMissing(format!(
				"{}: {SIGNATURE_ENTRY} is missing: {Error}",
				SignatureArchivePath.display()
			))
		})?;

		if Entry.size() > MAX_SIGNATURE_BYTES {
			return Err(InstallError::ContractInstallError::SignatureInvalid(
				format!(
					"{SIGNATURE_ENTRY} is {} bytes (limit {MAX_SIGNATURE_BYTES})",
					Entry.size()
				),
			));
		}

		Entry
			.take(MAX_SIGNATURE_BYTES + 1)
			.read_to_end(&mut SignatureBytes)
			.map_err(|Error| {
				InstallError::ContractInstallError::SignatureInvalid(format!(
					"{SIGNATURE_ENTRY} is unreadable: {Error}"
				))
			})?;
	}

	if SignatureBytes.len() as u64 > MAX_SIGNATURE_BYTES {
		return Err(InstallError::ContractInstallError::SignatureInvalid(
			format!(
				"{SIGNATURE_ENTRY} exceeds the {MAX_SIGNATURE_BYTES}-byte limit"
			),
		));
	}

	// The signature is verified over the raw manifest bytes before the
	// manifest is trusted for any digest comparison.
	let Signer = Cms_SignedData::Fn(&SignatureBytes, &ManifestBytes)?;

	let Manifest = Signature_Manifest::Fn(&ManifestBytes)?;

	let PackageBytes = fs::read(VSIXPath).map_err(|Error| {
		InstallError::ContractInstallError::ArchiveRead(format!(
			"{}: {Error}",
			VSIXPath.display()
		))
	})?;

	let VerifiedEntries = Signature_Package::Fn(&Manifest, &PackageBytes)?;

	// Every check beyond cryptographic integrity is recorded as a gap this
	// build cannot evaluate: the chain has no root data to anchor against
	// (or no issuer certificate to build from), and revocation and timestamp
	// are not modelled. A gap is never reported as a pass.
	let ChainGap = match Signer.IssuerCertificateEmbedded {
		true => SignatureReport::TrustGap::NoRootData,

		false => SignatureReport::TrustGap::ChainUnavailable,
	};

	let Evaluation = SignatureReport::TrustEvaluation {
		Chain: SignatureReport::TrustCheck::NotEvaluated(ChainGap),

		Revocation: SignatureReport::TrustCheck::NotEvaluated(
			SignatureReport::TrustGap::NotModelled,
		),

		Timestamp: SignatureReport::TrustCheck::NotEvaluated(
			SignatureReport::TrustGap::NotModelled,
		),
	};

	Ok(SignatureReport::ContractSignatureReport {
		SignerSubject: Signer.Subject,

		SignerIssuer: Signer.Issuer,

		SignerCertificateValid: Signer.CertificateValid,

		CertificateSHA256: Signer.CertificateSHA256,

		ManifestSHA256: Hosted::Digest::Bytes::Fn(&ManifestBytes),

		PackageSHA256: Hosted::Digest::Bytes::Fn(&PackageBytes),

		VerifiedEntries,

		Trust: SignatureReport::Trust::IntegrityOnlyUntrusted,

		Evaluation,
	})
}

use std::{
	fs::{self, File},
	io::Read,
	path::Path,
};

use zip::ZipArchive;

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::{InstallError, SignatureReport},
	Verify::{Cms_SignedData, Signature_Manifest, Signature_Package},
};

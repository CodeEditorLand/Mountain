//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::VerifiesSignedArchiveFixture: VerifiesSignedArchiveFixture
//!
//! Embedded fixture: a two-entry VSIX signed with Microsoft's VSIX scheme. The
//! `.signature.manifest` was produced by the official
//! `vsce-sign generatemanifest`, and `.signature.p7s` is a detached CMS
//! SignedData over those manifest bytes made with a throwaway self-signed RSA
//! certificate. The official `vsce-sign verify` reports
//! `ManifestPackageIntegrityPolicy succeeded` and
//! `SignatureIntegrityPolicy for primary signature succeeded` for it; its
//! trust/validity policy fails only because the test certificate is
//! self-signed, which is exactly the limit this crate documents.

const VSIX_BASE64:&str = "UEsDBBQAAAAIAHuwml3ZzqSXPQAAADwAAAAWAAAAZXh0ZW5zaW9uL3BhY2thZ2UuanNvbgXBUQqAIBBAwbu8bxP79TZGGwm2xbpGEN29mZdrLK32XYxMK7pOLt0JaDmEzFYfHyYEbrFeTyUzxxQT3w9QSwMEFAAAAAgAe7CaXWzqqKweAAAAHAAAABEAAABleHRlbnNpb24vbWFpbi5qc0utKMgvKinWS0wuySxLLElVsFXQ0FSwtVOorrUGAFBLAQIUABQAAAAIAHuwml3ZzqSXPQAAADwAAAAWAAAAAAAAAAAAAAAAAAAAAABleHRlbnNpb24vcGFja2FnZS5qc29uUEsBAhQAFAAAAAgAe7CaXWzqqKweAAAAHAAAABEAAAAAAAAAAAAAAAAAcQAAAGV4dGVuc2lvbi9tYWluLmpzUEsFBgAAAAACAAIAgwAAAL4AAAAAAA==";

const MANIFEST_BASE64:&str = "eyJwYWNrYWdlIjp7InNpemUiOjM0MywiZGlnZXN0cyI6eyJzaGEyNTYiOiIvZXI1WUNuYkI2U1ZMMnhmcWNxaWRCUm51Z3NTblNtN1F2Q1FaZmRheVNZPSJ9fSwiZW50cmllcyI6eyJaWGgwWlc1emFXOXVMM0JoWTJ0aFoyVXVhbk52Ymc9PSI6eyJzaXplIjo2MCwiZGlnZXN0cyI6eyJzaGEyNTYiOiJNb3ZpV21WclVUcXhORnVBMGNPQlhYR1JpTXE0Z2RtZjIweXBkYlBicnFjPSJ9fSwiWlhoMFpXNXphVzl1TDIxaGFXNHVhbk09Ijp7InNpemUiOjI4LCJkaWdlc3RzIjp7InNoYTI1NiI6IjBYYnloVGVYdW5aTU4vNVZodDNSNTNCSWpQM0I4L0FBS2drQVg4T1l2d009In19fX0=";

/// A second detached CMS signature over the same manifest bytes, produced by
/// OpenSSL with signed attributes (`contentType`, `signingTime`,
/// `messageDigest`, `signingCertificateV2`) and a different self-signed key.
/// `openssl cms -verify -noverify` reports `Verified OK`; the official
/// `vsce-sign verify` reports `SignatureIntegrityPolicy for primary signature
/// succeeded`. This covers the signed-attrs branch (messageDigest check and
/// RFC 5652 SET re-tagging of the DER attributes before RSA verification).
const P7S_WITH_ATTRIBUTES_BASE64:&str = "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";

/// The embedded fixture verifies end to end (CMS signature over the manifest,
/// package digest, per-entry digests and full coverage); tampering produces
/// the distinct failure statuses, and the strict entry point refuses an
/// integrity-only result as untrusted.
#[test]
fn verifies_signed_fixture_and_reports_tampering() {

	let Vsix = STANDARD.decode(VSIX_BASE64).expect("fixture vsix base64");

	let Manifest =
		STANDARD.decode(MANIFEST_BASE64).expect("fixture manifest base64");

	let P7s = STANDARD.decode({ let Eliminated: &str = "MIIEgwYJKoZIhvcNAQcCoIIEdDCCBHACAQExDTALBglghkgBZQMEAgEwCwYJKoZIhvcNAQcBoIIC5TCCAuEwggHJoAMCAQICCQDN0IpiZl5QZTANBgkqhkiG9w0BAQsFADAwMRMwEQYDVQQKEwpMYW5kIFRlc3RzMRkwFwYDVQQDExBMYW5kIFRlc3QgU2lnbmVyMB4XDTI2MTIyNTIwMDM1NVoXDTMxMTIyNjIwMDM1NVowMDETMBEGA1UEChMKTGFuZCBUZXN0czEZMBcGA1UEAxMQTGFuZCBUZXN0IFNpZ25lcjCCASIwDQYJKoZIhvcNAQEBBQADggEPADCCAQoCggEBAMkMLxlEYvmeNWNuY7WeR5QN5xleEmjbkCNKxCtZtb4KNTa/f6lnkiMxc5EbhQK1uQVVhJRKTtYQ654QuXPMGTn7qbDixH1qSODF2aUeUBluU1DV4Ua8L8rzI3qDOGGF8NPr37wWzNdqfIZirfaSXngMoFj3JKeWI+lLP9XwsVAVd65vVvQDVJHSGsA+r4OEeoGv9y+sPpIynrknTKkMfCqoybfoFqtfCogZWdiL9oj/qP5QRwrldPGX8BMgQOjdsOY0IGVOc9tDd+dusRRTw3QyEGrI0TojXFZ0EvyGUqDngEIhtjx+jOhLG56m56T7NPyDmfJkHXuNHJUQowYyeR0CAwEAATANBgkqhkiG9w0BAQsFAAOCAQEAD5by+l628ACYJnypA4jNbO2Yk9ewDzx7YZ2tDDWUHfdqvahN8jdEG4A6Z/+VFx9YY1XABd6ZR9FKQN1X653CLfJ+vUk6rDfGA7qKQRgBtyGb+8zg4kv+bg99lTiN4tdnpBUbRN3Vsz9ZGYWuOcDZ5KV4pyFgwJM+B1p89Lo86mmQsnlRCY56XAqM9MZj2DQ+H106rtNPgonDQIgBSORJ/Atbz2+TLoeMxwT6eZ0MweOHbfsjOZtVglKVzw5qgRQxxd9H11bxVbSuYllQ1AtpOG2MN381d/HcyJiIAQq0eE8R5MM1VKaRc/YUt64PNDT01le6IfPZw6ewN7vNwZXW9TGCAWQwggFgAgEBMD0wMDETMBEGA1UEChMKTGFuZCBUZXN0czEZMBcGA1UEAxMQTGFuZCBUZXN0IFNpZ25lcgIJAM3QimJmXlBlMAsGCWCGSAFlAwQCATALBgkqhkiG9w0BAQEEggEALlimufM2UJ3IDPd+Z9EhKAcVMU9K6v3mGhvc/PERovIlbta/eQH3TwubJohVvHzPe5JVPMCOnts6pUH+9UgYJFZjA7xNPJVMmOASuqBIOQPgwSR2LnX7OUqLs99vyRcE/2qj41Ch1f2a6nVvGGMh1MjtolXrStRWahbqayci0BJNYSDQRv8aEbBXyBrFRrqVWaXwIQ2Y43nAV+Dj4prMazYdrF6wJwJyCwou9iyD2bwmkuq5VcXgmCGNF6AkS1UtlTpGS+FHDJalhwhtrXb09YC7IbbPFx6j+VpiziiYqXwbU4aX3VaqnW0KzFM010iNfqxm7KqeYuGfy+duw2CLUA=="; Eliminated }).expect("fixture p7s base64");

	let Root = std::env::temp_dir().join(format!(
		"land-vsix-signature-{}-{}",

		std::process::id(),

		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	));

	std::fs::create_dir_all(&Root).expect("create fixture root");

	let VsixPath = Root.join("fixture.vsix");

	let ArchivePath = Root.join("fixture.signature.zip");

	std::fs::write(&VsixPath, &Vsix).expect("write fixture vsix");

	std::fs::write(
		&ArchivePath,

		Archive_With(&[
			(".signature.manifest", Manifest.as_slice()),

			(".signature.p7s", P7s.as_slice()),
		]),
	)
	.expect("write fixture archive");

	let Report = Verify_Signature_Archive::Fn(&VsixPath, &ArchivePath)
		.expect("embedded fixture signature verifies");

	assert_eq!(Report.VerifiedEntries, 2);

	assert_eq!(Report.Trust, SignatureReport::Trust::IntegrityOnlyUntrusted);

	// The fixture signer is a throwaway self-signed certificate: it is its own
	// root candidate (chain material present) but no trust-root data anchors
	// it, and revocation and timestamp are not modelled. Every
	// beyond-integrity check is an explicit gap, never a pass.
	assert_eq!(
		Report.Evaluation,

		SignatureReport::TrustEvaluation {
			Chain: SignatureReport::TrustCheck::NotEvaluated(
				SignatureReport::TrustGap::NoRootData
			),
			Revocation: SignatureReport::TrustCheck::NotEvaluated(
				SignatureReport::TrustGap::NotModelled
			),
			Timestamp: SignatureReport::TrustCheck::NotEvaluated(
				SignatureReport::TrustGap::NotModelled
			),
		}
	);

	assert!(!Report.Evaluation.Is_Fully_Anchored());

	assert_eq!(Report.Evaluation.Gaps().len(), 3);

	assert_eq!(Report.CertificateSHA256.len(), 64);

	assert!(
		Report
			.CertificateSHA256
			.bytes()
			.all(|Byte| Byte.is_ascii_hexdigit() && !Byte.is_ascii_uppercase())
	);

	assert!(
		Report.SignerSubject.contains("Land Test Signer"),

		"unexpected subject: {}",

		Report.SignerSubject
	);

	assert!(
		Report.SignerIssuer.contains("Land Test Signer"),

		"unexpected issuer: {}",

		Report.SignerIssuer
	);

	assert_eq!(Report.PackageSHA256, Hosted::Digest::Bytes::Fn(&Vsix));

	assert_eq!(Report.ManifestSHA256, Hosted::Digest::Bytes::Fn(&Manifest));

	// Strict entry point: integrity verified, signer not anchored -> untrusted.
	assert!(matches!(
		Require_Trusted::Fn(&VsixPath, &ArchivePath),

		Err(InstallError::ContractInstallError::SignatureUntrusted(_))
	));

	// The strict decision with an explicit pin list: no pins stays fail-closed,
	// a different certificate's pin is refused, and the signer certificate's
	// own SHA-256 pin is accepted as `TrustedAnchor`.
	assert!(matches!(
		Require_Trusted::With_Anchors(&VsixPath, &ArchivePath, &[]),

		Err(InstallError::ContractInstallError::SignatureUntrusted(_))
	));

	assert!(matches!(
		Require_Trusted::With_Anchors(
			&VsixPath,

			&ArchivePath,

			&["c".repeat(64)]
		),

		Err(InstallError::ContractInstallError::SignatureUntrusted(_))
	));

	let Anchored = Require_Trusted::With_Anchors(
		&VsixPath,

		&ArchivePath,

		&[Report.CertificateSHA256.clone()],
	)
	.expect("pinned signer certificate is accepted");

	assert_eq!(Anchored.Trust, SignatureReport::Trust::TrustedAnchor);

	assert_eq!(Anchored.CertificateSHA256, Report.CertificateSHA256);

	// The pin anchors the leaf certificate only: the evaluation keeps its
	// not-evaluated gaps and the pin never reports them as passed.
	assert_eq!(Anchored.Evaluation, Report.Evaluation);

	assert!(!Anchored.Evaluation.Is_Fully_Anchored());

	// Any change to the package breaks the manifest package digest.
	let mut Tampered = Vsix.clone();

	Tampered.push(0);

	let TamperedPath = Root.join("tampered.vsix");

	std::fs::write(&TamperedPath, &Tampered).expect("write tampered vsix");

	assert!(matches!(
		Verify_Signature_Archive::Fn(&TamperedPath, &ArchivePath),

		Err(InstallError::ContractInstallError::SignaturePackageMismatch(_))
	));

	// Any change to the manifest breaks the CMS signature over its bytes.
	let mut BadManifest = Manifest.clone();

	let Last = BadManifest.len() - 1;

	BadManifest[Last] ^= 0x01;

	let BadManifestArchive = Root.join("bad-manifest.signature.zip");

	std::fs::write(
		&BadManifestArchive,

		Archive_With(&[
			(".signature.manifest", BadManifest.as_slice()),

			(".signature.p7s", P7s.as_slice()),
		]),
	)
	.expect("write archive with modified manifest");

	assert!(matches!(
		Verify_Signature_Archive::Fn(&VsixPath, &BadManifestArchive),

		Err(InstallError::ContractInstallError::SignatureInvalid(_))
	));

	// A signature blob that is not a CMS structure is invalid.
	let BadP7sArchive = Root.join("bad-p7s.signature.zip");

	std::fs::write(
		&BadP7sArchive,

		Archive_With(&[
			(".signature.manifest", Manifest.as_slice()),

			(".signature.p7s", b"not a CMS structure".as_slice()),
		]),
	)
	.expect("write archive with bad p7s");

	assert!(matches!(
		Verify_Signature_Archive::Fn(&VsixPath, &BadP7sArchive),

		Err(InstallError::ContractInstallError::SignatureInvalid(_))
	));

	// Missing manifest and missing signature are distinct statuses.
	let NoManifest = Root.join("no-manifest.signature.zip");

	std::fs::write(
		&NoManifest,

		Archive_With(&[(".signature.p7s", P7s.as_slice())]),
	)
	.expect("write archive without manifest");

	assert!(matches!(
		Verify_Signature_Archive::Fn(&VsixPath, &NoManifest),

		Err(InstallError::ContractInstallError::SignatureManifestMissing(_))
	));

	let NoSignature = Root.join("no-signature.signature.zip");

	std::fs::write(
		&NoSignature,

		Archive_With(&[(".signature.manifest", Manifest.as_slice())]),
	)
	.expect("write archive without p7s");

	assert!(matches!(
		Verify_Signature_Archive::Fn(&VsixPath, &NoSignature),

		Err(InstallError::ContractInstallError::SignatureMissing(_))
	));

	// A non-zip signature archive and a missing path are refused.
	let Garbage = Root.join("garbage.signature.zip");

	std::fs::write(&Garbage, b"not a zip").expect("write garbage archive");

	assert!(matches!(
		Verify_Signature_Archive::Fn(&VsixPath, &Garbage),

		Err(InstallError::ContractInstallError::SignatureArchiveInvalid(_))
	));

	assert!(matches!(
		Verify_Signature_Archive::Fn(
			&VsixPath,

			&Root.join("absent.signature.zip")
		),

		Err(InstallError::ContractInstallError::SourceMissing(_))
	));

	assert!(matches!(
		Verify_Signature_Archive::Fn(&Root.join("absent.vsix"), &ArchivePath),

		Err(InstallError::ContractInstallError::SourceMissing(_))
	));

	let _ = std::fs::remove_dir_all(&Root);
}

fn Archive_With(Entries:&[(&str, &[u8])]) -> Vec<u8> {

	let mut Writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));

	let Options = zip::write::SimpleFileOptions::default();

	for (Name, Content) in Entries {
		Writer.start_file(*Name, Options).expect("start archive entry");

		Writer.write_all(Content).expect("write archive entry");
	}

	Writer.finish().expect("finish archive").into_inner()
}

/// The signed-attrs fixture verifies through the messageDigest and SET
/// re-tagging branch, reports its own signer, and a manifest change breaks
/// either the messageDigest attribute or the RSA signature.
#[test]
fn verifies_signed_attributes_fixture() {

	let Vsix = STANDARD.decode(VSIX_BASE64).expect("fixture vsix base64");

	let Manifest =
		STANDARD.decode(MANIFEST_BASE64).expect("fixture manifest base64");

	let P7s = STANDARD
		.decode(P7S_WITH_ATTRIBUTES_BASE64)
		.expect("signed-attrs fixture p7s base64");

	let Root = std::env::temp_dir().join(format!(
		"land-vsix-signature-attrs-{}-{}",

		std::process::id(),

		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	));

	std::fs::create_dir_all(&Root).expect("create fixture root");

	let VsixPath = Root.join("fixture.vsix");

	let ArchivePath = Root.join("fixture.signature.zip");

	std::fs::write(&VsixPath, &Vsix).expect("write fixture vsix");

	std::fs::write(
		&ArchivePath,

		Archive_With(&[
			(".signature.manifest", Manifest.as_slice()),

			(".signature.p7s", P7s.as_slice()),
		]),
	)
	.expect("write fixture archive");

	let Report = Verify_Signature_Archive::Fn(&VsixPath, &ArchivePath)
		.expect("signed-attrs fixture verifies");

	assert_eq!(Report.VerifiedEntries, 2);

	assert_eq!(Report.Trust, SignatureReport::Trust::IntegrityOnlyUntrusted);

	assert!(
		Report.SignerSubject.contains("Land Test Signer Two"),

		"unexpected subject: {}",

		Report.SignerSubject
	);

	// A manifest change breaks the messageDigest attribute (and the RSA
	// signature over the signed attributes).
	let mut BadManifest = Manifest.clone();

	let Last = BadManifest.len() - 1;

	BadManifest[Last] ^= 0x01;

	let BadArchive = Root.join("bad-manifest.signature.zip");

	std::fs::write(
		&BadArchive,

		Archive_With(&[
			(".signature.manifest", BadManifest.as_slice()),

			(".signature.p7s", P7s.as_slice()),
		]),
	)
	.expect("write archive with modified manifest");

	assert!(matches!(
		Verify_Signature_Archive::Fn(&VsixPath, &BadArchive),

		Err(InstallError::ContractInstallError::SignatureInvalid(_))
	));

	// A flipped signature byte is rejected by the RSA check.
	let mut BadP7s = P7s.clone();

	let Last = BadP7s.len() - 1;

	BadP7s[Last] ^= 0x01;

	let BadSignatureArchive = Root.join("bad-signature.signature.zip");

	std::fs::write(
		&BadSignatureArchive,

		Archive_With(&[
			(".signature.manifest", Manifest.as_slice()),

			(".signature.p7s", BadP7s.as_slice()),
		]),
	)
	.expect("write archive with modified signature");

	assert!(matches!(
		Verify_Signature_Archive::Fn(&VsixPath, &BadSignatureArchive),

		Err(InstallError::ContractInstallError::SignatureInvalid(_))
	));

	let _ = std::fs::remove_dir_all(&Root);
}

use std::io::Write;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::{InstallError, SignatureReport},
	Verify::{
		Verify_Signature_Archive,
		Verify_Signature_Archive::Require_Trusted,
	},
};

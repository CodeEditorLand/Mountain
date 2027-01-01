//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify: VSIX verification
//!
//! ## Contract
//!
//! - `Verify_SHA256::Fn`: compares a VSIX file's SHA-256 with an expected
//!   digest.
//! - `Verify_Signature::Fn`: single-path entry point. A VSIX signature is
//!   detached (`.signature.manifest` + `.signature.p7s` live in a separate
//!   `.signature.zip` archive), so a bare path is refused with
//!   `SignatureArchiveRequired` instead of a silent pass.
//! - `Verify_Signature_Archive::Fn(<VSIXPath>, <SignatureArchivePath>) ->
//!   Result<SignatureReport::ContractSignatureReport,
//!   InstallError::ContractInstallError>`: verifies the Microsoft VSIX signing
//!   scheme: reads `.signature.manifest` and `.signature.p7s` from the archive,
//!   verifies the CMS/PKCS#7 RSA signature over the manifest bytes against an
//!   embedded signer certificate, then checks the manifest's package
//!   size/SHA-256, every listed entry's presence/size/SHA-256, and that no
//!   package file entry is left unlisted.
//!   `Verify_Signature_Archive::Require_Trusted::Fn` is the strict variant: it
//!   accepts a successful integrity report only when the signer certificate's
//!   SHA-256 matches an operator-configured pin (`Trusted_Signer_SHA256`) and
//!   the certificate is inside its validity window; otherwise it refuses with
//!   `SignatureUntrusted`.
//! - `Signature_Manifest::Fn`: parses `.signature.manifest` (base64 entry keys
//!   and base64 SHA-256 digests, as produced by `vsce-sign generatemanifest`).
//! - `Signature_Package::Fn`: checks a package byte image against a parsed
//!   manifest and returns the number of verified entries.
//! - `Cms_SignedData::Fn`: DER/CMS `SignedData` parser and RSA PKCS#1 v1.5
//!   signature check over the manifest (or its signed attributes).
//!
//! ## Limits
//!
//! - `Verify_Signature_Archive::Fn` is integrity only: no certificate-chain,
//!   revocation, timestamp or Microsoft root policy check exists in this crate.
//!   It proves the manifest was signed by the key in the embedded certificate
//!   and that the package matches the manifest; the report says so through
//!   `SignatureReport::Trust::IntegrityOnlyUntrusted` and a
//!   `SignatureReport::TrustEvaluation` whose chain, revocation and timestamp
//!   checks are `TrustCheck::NotEvaluated` gaps (`TrustGap::NoRootData` or
//!   `ChainUnavailable` for the chain, `TrustGap::NotModelled` for revocation
//!   and timestamp). Trust requires an explicit leaf-certificate SHA-256 pin
//!   through `Require_Trusted::Fn` (`Trusted_Signer_SHA256`); with no pin
//!   configured it stays fail-closed.
//! - Only CMS `SignedData` with one `SignerInfo`, RSA PKCS#1 v1.5 and
//!   SHA-256/384/512 is verified; ECDSA, RSA-PSS, SHA-1 and multi-signer
//!   structures are refused as `SignatureUnsupported`.
//! - The signature archive is taken from the caller; `Gallery::API::Download`
//!   fetches a registry-published archive and calls this owner, but the archive
//!   is not matched to a registry-published digest and the trust model stays
//!   integrity-only plus the operator leaf-certificate pin.

/// Compares a VSIX file's SHA-256 with an expected digest.
pub mod Verify_SHA256;

/// Single-path signature entry point (requires the detached archive).
pub mod Verify_Signature;

/// Verifies a VSIX against its detached signature archive.
pub mod Verify_Signature_Archive;

/// Parses `.signature.manifest`.
pub mod Signature_Manifest;

/// Checks a VSIX package against a parsed signature manifest.
pub mod Signature_Package;

/// Parses and verifies a CMS/PKCS#7 `SignedData` signature.
pub mod Cms_SignedData;

/// Operator-configured signer-certificate SHA-256 pins for `Require_Trusted`.
pub mod Trusted_Signer_SHA256;

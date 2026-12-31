//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Contract::SignatureReport: SignatureReport

/// Trust classification of the signer of a VSIX whose integrity checks passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
	/// The CMS/PKCS#7 signature over `.signature.manifest` verified against an
	/// embedded signer certificate and every manifest digest matched the
	/// package, but the certificate chain was not anchored in a trust store
	/// and revocation, timestamp and root policies were not evaluated. The
	/// signer's identity is therefore proven only as "whoever owns the
	/// embedded key".
	IntegrityOnlyUntrusted,

	/// The integrity checks passed, the signer certificate was inside its
	/// validity window, and its SHA-256 matched an operator-configured pin
	/// (`LAND_EXTENSION_TRUST_ANCHOR_SHA256` or the product document's
	/// `extensionsGallery.trustedSignerSHA256`). This is a leaf-certificate
	/// pin, not a chain/revocation/timestamp policy; only
	/// `Require_Trusted::Fn` produces this state.
	TrustedAnchor,
}

/// Evidence produced by `Verify_Signature_Archive::Fn` for a signed VSIX whose
/// integrity checks all passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractSignatureReport {
	/// Subject distinguished name of the embedded signer certificate.
	pub SignerSubject:String,

	/// Issuer distinguished name of the embedded signer certificate.
	pub SignerIssuer:String,

	/// Whether the embedded signer certificate was inside its validity window
	/// at verification time.
	pub SignerCertificateValid:bool,

	/// Lowercase hex SHA-256 of the embedded signer certificate's DER bytes
	/// (the exact value a `trustedSignerSHA256` pin must name).
	pub CertificateSHA256:String,

	/// Lowercase hex SHA-256 of the `.signature.manifest` bytes covered by the
	/// CMS signature.
	pub ManifestSHA256:String,

	/// Lowercase hex SHA-256 of the VSIX file bytes covered by the manifest.
	pub PackageSHA256:String,

	/// Number of manifest entries whose archive presence, size and SHA-256
	/// were verified.
	pub VerifiedEntries:usize,

	/// Trust state of the signer; see `Trust`.
	pub Trust:Trust,
}

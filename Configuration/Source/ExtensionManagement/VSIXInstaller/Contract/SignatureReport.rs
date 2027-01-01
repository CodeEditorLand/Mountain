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

/// Why a signature-trust check beyond cryptographic integrity was not
/// evaluated by this build.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrustGap {
	/// No trust store or trusted-root data is modelled by this build, so a
	/// certificate chain cannot be anchored to a root.
	#[default]
	NoRootData,

	/// The signed data carries no issuer certificate to build a chain from.
	ChainUnavailable,

	/// The check is not modelled by this build: revocation lists (CRL/OCSP)
	/// and trusted timestamps (RFC 3161) are never fetched or verified.
	NotModelled,
}

/// Whether one signature-trust check beyond cryptographic integrity was
/// evaluated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrustCheck {
	/// The check was evaluated and the signer passed it.
	Passed,

	/// The check was not evaluated; the reason is recorded in `TrustGap`.
	#[default]
	NotEvaluated(TrustGap),
}

/// What the signature-trust evaluation could determine beyond integrity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrustEvaluation {
	/// Whether the signer certificate's chain was anchored to a trusted root.
	pub Chain: TrustCheck,

	/// Whether the signer certificate was checked against a revocation list.
	pub Revocation: TrustCheck,

	/// Whether the signature carried a verified trusted timestamp.
	pub Timestamp: TrustCheck,
}

impl TrustEvaluation {
	/// Nothing beyond integrity was evaluated: the chain has no root data,
	/// revocation and timestamp are not modelled. This is the state of every
	/// report `Verify_Signature_Archive::Fn` produces.
	pub fn Not_Evaluated() -> Self {
		TrustEvaluation {
			Chain: TrustCheck::NotEvaluated(TrustGap::NoRootData),

			Revocation: TrustCheck::NotEvaluated(TrustGap::NotModelled),

			Timestamp: TrustCheck::NotEvaluated(TrustGap::NotModelled),
		}
	}

	/// Whether every check beyond integrity was actually evaluated and
	/// passed. Always `false` for a report this build produces.
	pub fn Is_Fully_Anchored(&self) -> bool {
		matches!(self.Chain, TrustCheck::Passed)
			&& matches!(self.Revocation, TrustCheck::Passed)
			&& matches!(self.Timestamp, TrustCheck::Passed)
	}

	/// A human-readable list of the checks that were not evaluated, for
	/// refusal messages and logs. Empty when every check passed.
	pub fn Gaps(&self) -> Vec<String> {
		let mut Out: Vec<String> = Vec::new();

		for (Name, Check) in [
			("certificate chain", self.Chain),
			("revocation", self.Revocation),
			("timestamp", self.Timestamp),
		] {
			if let TrustCheck::NotEvaluated(Reason) = Check {
				Out.push(format!("{} ({})", Name, Reason.As_Str()));
			}
		}

		Out
	}
}

impl TrustGap {
	/// Stable word for one gap reason, used in refusal messages and logs.
	pub fn As_Str(&self) -> &'static str {
		match self {
			TrustGap::NoRootData => "no root data",

			TrustGap::ChainUnavailable => "chain unavailable",

			TrustGap::NotModelled => "not modelled",
		}
	}
}

/// Evidence produced by `Verify_Signature_Archive::Fn` for a signed VSIX whose
/// integrity checks all passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractSignatureReport {
	/// Subject distinguished name of the embedded signer certificate.
	pub SignerSubject: String,

	/// Issuer distinguished name of the embedded signer certificate.
	pub SignerIssuer: String,

	/// Whether the embedded signer certificate was inside its validity window
	/// at verification time.
	pub SignerCertificateValid: bool,

	/// Lowercase hex SHA-256 of the embedded signer certificate's DER bytes
	/// (the exact value a `trustedSignerSHA256` pin must name).
	pub CertificateSHA256: String,

	/// Lowercase hex SHA-256 of the `.signature.manifest` bytes covered by the
	/// CMS signature.
	pub ManifestSHA256: String,

	/// Lowercase hex SHA-256 of the VSIX file bytes covered by the manifest.
	pub PackageSHA256: String,

	/// Number of manifest entries whose archive presence, size and SHA-256
	/// were verified.
	pub VerifiedEntries: usize,

	/// Trust state of the signer; see `Trust`.
	pub Trust: Trust,

	/// What the trust policy could evaluate beyond integrity; see
	/// `TrustEvaluation`. Every check this build cannot perform is recorded as
	/// a `TrustCheck::NotEvaluated` gap, never as a pass.
	pub Evaluation: TrustEvaluation,
}

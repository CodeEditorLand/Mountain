//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Trusted_Signer_SHA256: configured signer-certificate pins
//!
//! ## Contract
//!
//! - `Parse(Text) -> Vec<String>`: splits one pin list on commas, semicolons
//!   and whitespace and keeps only full 64-hex SHA-256 digests, lowercased and
//!   deduplicated. Any other token (an empty item, a short digest, a path, a
//!   PEM block) is ignored.
//! - `Collect() -> Vec<String>`: the union of the
//!   `LAND_EXTENSION_TRUST_ANCHOR_SHA256` environment variable and the authored
//!   product document's `extensionsGallery.trustedSignerSHA256` pins (read
//!   through `Common::Probe::Gallery`). An empty list means no signer is
//!   trusted: callers stay fail-closed.
//! - `Matches(CertificateSHA256, Anchors) -> bool`: exact (case-insensitive)
//!   membership of one signer-certificate SHA-256 in the configured pins.
//!
//! ## Limits
//!
//! - This is a leaf-certificate pin policy, not a certificate-chain,
//!   revocation, timestamp or Microsoft-root policy: a pin trusts exactly the
//!   certificate whose DER bytes hash to it. Pins are never fetched from the
//!   gallery or any network source; they are operator configuration only.
//! - The environment variable is read on every call so a test or a host can set
//!   it without a rebuild; the product document's pins are projected into
//!   `Common::Generated::ProductIdentity` by `Maintain Codegen Identity`
//!   (editing the product document requires regenerating that projection).

/// Environment variable carrying comma/semicolon/whitespace-separated signer
/// certificate SHA-256 pins (SCREAMING_SNAKE_CASE by convention).
pub(crate) const ENVIRONMENT_KEY: &str = "LAND_EXTENSION_TRUST_ANCHOR_SHA256";

/// Splits one pin list into lowercased, deduplicated, full SHA-256 digests.
pub(crate) fn Parse(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Token in Text.split(|Character: char| {
		Character == ',' || Character == ';' || Character.is_whitespace()
	}) {
		let Token = Token.trim();

		if Token.is_empty() || !Hosted::Digest::Is_Valid::Fn(Token) {
			continue;
		}

		let Normalised = Token.to_ascii_lowercase();

		if !Out.contains(&Normalised) {
			Out.push(Normalised);
		}
	}

	Out
}

/// Collects the configured signer-certificate pins (environment plus authored
/// product).
pub(crate) fn Collect() -> Vec<String> {
	let mut Anchors: Vec<String> = Vec::new();

	if let Some(Text) = Hosted::Environment::Read::String(ENVIRONMENT_KEY) {
		Anchors.extend(Parse(&Text));
	}

	let Product = Common::Probe::Gallery::Trusted_Signer_SHA256();

	if !Product.is_empty() {
		Anchors.extend(Parse(&Product.join(",")));
	}

	Anchors.sort();

	Anchors.dedup();

	Anchors
}

/// Whether `CertificateSHA256` is exactly one of the configured pins.
pub(crate) fn Matches(CertificateSHA256: &str, Anchors: &[String]) -> bool {
	let Candidate = CertificateSHA256.trim();

	if Candidate.is_empty() {
		return false;
	}

	Anchors.iter().any(|Anchor| Anchor.eq_ignore_ascii_case(Candidate))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parses_only_full_sha256_pins() {
		let Lower = "a".repeat(64);

		let Upper = "B".repeat(64);

		let Text = format!(
			"  {Lower} , {Upper}; not-a-digest\t{}\n{Lower} ",
			"c".repeat(63)
		);

		assert_eq!(
			Parse(&Text),
			vec![Lower.clone(), Upper.to_ascii_lowercase()]
		);

		assert!(Parse("").is_empty());

		assert!(Parse("   , ;  ").is_empty());

		assert!(Parse(&"z".repeat(64)).is_empty());

		assert!(Parse("-----BEGIN CERTIFICATE-----").is_empty());
	}

	#[test]
	fn matches_only_an_exact_pin() {
		let Pin = "b".repeat(64);

		assert!(Matches(&Pin, &[Pin.clone()]));

		assert!(Matches(&Pin.to_ascii_uppercase(), &[Pin.clone()]));

		assert!(!Matches(&Pin, &[]));

		assert!(!Matches("", &[Pin.clone()]));

		assert!(!Matches(&"c".repeat(64), &[Pin]));
	}
}

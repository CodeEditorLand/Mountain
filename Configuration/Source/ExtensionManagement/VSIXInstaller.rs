//! # LibraryMountain::ExtensionManagement::VSIXInstaller: VSIX archive installation
//!
//! ## Contract
//!
//! - `InstallVSIX::Fn(<VSIXPath>, <InstallRoot>) ->
//!   Result<InstallOutcome::ContractInstallOutcome,
//!   InstallError::ContractInstallError>`: reads `extension/package.json`
//!   facts, installs the `extension/` payload under
//!   `<InstallRoot>/<publisher>.<name>-<version>`, reuses a valid existing
//!   install (healing executable bits) or replaces an unreadable one, sets
//!   `IsBuiltin = false`, and returns the outcome. Extraction goes to a sibling
//!   staging directory and is swapped into place only after the staged manifest
//!   parses; a failed extraction, manifest or swap leaves the previous install
//!   intact (mechanism: staging + rename).
//! - `InstallVSIX_WithPlatform::Fn(<VSIXPath>, <InstallRoot>,
//!   <TargetPlatform>)`: the same install for a platform-specific VSIX. A
//!   concrete platform is appended to the install directory
//!   (`<publisher>.<name>-<version>-<targetPlatform>`) and stamped on the
//!   returned description; `universal`/`undefined`/absent keep the plain
//!   directory.
//! - `Verify_SHA256::Fn(<Path>, <ExpectedHex>) -> Result<(),
//!   InstallError::ContractInstallError>`: compares the SHA-256 of a VSIX file
//!   against an expected digest and fails with `ChecksumMismatch` when they
//!   differ; an empty expected digest is a no-op.
//! - `Verify_Signature::Fn(<Path>) -> Result<(),
//!   InstallError::ContractInstallError>`: the single-path entry point. VSIX
//!   signatures are detached: the `.signature.manifest` and `.signature.p7s`
//!   live in a separate `.signature.zip` archive, so an existing path is
//!   refused with `SignatureArchiveRequired` (a named, actionable error, never
//!   a silent pass) and a missing path is `SourceMissing`.
//! - `Verify_Signature_Archive::Fn(<VSIXPath>, <SignatureArchivePath>) ->
//!   Result<SignatureReport::ContractSignatureReport,
//!   InstallError::ContractInstallError>`: verifies the Microsoft VSIX signing
//!   scheme end to end for integrity: reads `.signature.manifest` and
//!   `.signature.p7s` from the archive, verifies the CMS/PKCS#7 RSA signature
//!   over the manifest bytes against an embedded signer certificate, then
//!   checks the manifest's package size/SHA-256, every listed entry's
//!   presence/size/SHA-256 and full entry coverage. Distinct statuses report a
//!   missing archive entry, malformed manifest, invalid CMS signature, package
//!   mismatch, missing/tampered/unlisted entry and unsupported CMS algorithm.
//!   The report also carries a typed trust evaluation: the certificate chain,
//!   revocation and timestamp are recorded as `TrustCheck::NotEvaluated` gaps,
//!   never as passes. `Require_Trusted::Fn` accepts the report only when the
//!   signer certificate is valid and its SHA-256 matches an operator-configured
//!   pin (`LAND_EXTENSION_TRUST_ANCHOR_SHA256` or the product document's
//!   `extensionsGallery.trustedSignerSHA256`), answering it as
//!   `Trust::TrustedAnchor`; with no pins, an expired certificate or an
//!   unlisted certificate it refuses with `SignatureUntrusted`.
//! - `UninstallExtension::Fn(<InstallDir>) -> Result<(),
//!   InstallError::ContractInstallError>`: recursively deletes the install
//!   directory (or removes a corrupt regular-file install slot); `Ok` when
//!   already absent.
//! - `ReadFullManifest::Fn(<VSIXPath>) -> Result<Value,
//!   InstallError::ContractInstallError>`: reads and parses
//!   `extension/package.json` without extracting or resolving NLS.
//! - `HealExecutableBits::Fn(<InstalledAt>)` (Unix): promotes executable bits
//!   on files matching the bin-segment or executable-magic heuristic, skipping
//!   `node_modules`; errors are swallowed.
//! - `BuildDescription::Fn(<InstalledAt>) ->
//!   Result<ExtensionDescriptionStateDTO, InstallError::ContractInstallError>`: reads the
//!   installed `package.json`, projects it through the shared
//!   `Hosted::ExtensionManifest::Parse::Fn` snapshot and
//!   `ExtensionDescriptionStateDTO::ProjectManifest`, stamps the canonical
//!   `file://` `ExtensionLocation`, `IsBuiltin = false`, and the
//!   `TargetPlatform`/`InstalledTimestamp` install metadata from `__metadata`,
//!   and maps an unreadable or unparseable `package.json` to
//!   `ManifestMissing`.
//! - Refuses a missing source with
//!   `InstallError::ContractInstallError::SourceMissing`, archive, manifest or
//!   field failures with `ArchiveRead`/`ManifestMissing`/
//!   `ManifestFieldMissing`, an unsafe publisher/name/version field with
//!   `ManifestFieldInvalid`, IO failures with `FilesystemIO` (mechanism:
//!   `Result`/`map_err`), and zip-slip entries with `ArchiveRead`.
//!
//! ## Limits
//!
//! - `InstallVSIX::Fn` itself does not verify a signature or checksum, and
//!   installation (`BuildDescription::Fn` included) does not resolve NLS
//!   placeholders in the manifest. `Verify_SHA256::Fn` is a hook the install
//!   callers run when gallery metadata or an install request carries a digest;
//!   `InstallVSIX::Fn` does not know the expected digest.
//! - Signature verification is integrity-only; the install path verifies a
//!   caller-supplied detached `.signature.zip` archive, and
//!   `Gallery::API::Download` fetches a registry-published archive and runs the
//!   same verification (the archive is not matched to a registry-published
//!   digest). The CMS signature and manifest digests are verified, but no
//!   certificate-chain, revocation, timestamp or Microsoft root policy exists
//!   in this crate, so a successful `Verify_Signature_Archive::Fn` proves the
//!   package matches a manifest signed by the embedded key, not that the signer
//!   is a trusted publisher. Its `TrustEvaluation` records the chain
//!   (`NoRootData` when chain material is embedded, `ChainUnavailable`
//!   otherwise) and revocation/timestamp (`NotModelled`) as explicit gaps.
//!   `Require_Trusted::Fn` adds only an operator leaf-certificate pin on top of
//!   that; it evaluates no chain, revocation or timestamp, and with no pin
//!   configured it stays fail-closed.
//! - An existing install whose manifest parses is returned as-is without
//!   comparing VSIX contents.
//! - A crash between the staging rename and the backup cleanup can leave a
//!   hidden `.<publisher>.<name>-<version>.backup-*` directory under the
//!   install root. Successful and idempotent installs sweep hidden
//!   `.{base}.backup-*` / `.{base}.staging-*` siblings older than one hour
//!   through `Install::SweepStaleSiblings::Fn`; younger leftovers are kept so a
//!   concurrent install can still restore its backup.
//! - `HealExecutableBits::Fn` is Unix-only and best-effort.

/// Install outcome, manifest facts and install error types.
pub mod Contract;

/// VSIX install, uninstall and executable-bit healing.
pub mod Install;

/// Checksum and signature verification exits.
pub mod Verify;

/// VSIX archive reading and payload extraction.
pub mod Archive;

#[cfg(test)]
mod Test;

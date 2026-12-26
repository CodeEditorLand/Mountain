//! # LibraryMountain::ExtensionManagement::VSIXInstaller: VSIX archive installation
//!
//! ## Contract
//!
//! - `InstallVSIX::Fn(<VSIXPath>, <InstallRoot>) ->
//!   Result<InstallOutcome::Struct, InstallError::Enum>`: reads
//!   `extension/package.json` facts, installs the `extension/` payload under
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
//!   InstallError::Enum>`: compares the SHA-256 of a VSIX file against an
//!   expected digest and fails with `ChecksumMismatch` when they differ; an
//!   empty expected digest is a no-op.
//! - `Verify_Signature::Fn(<Path>) -> Result<(), InstallError::Enum>`: the
//!   explicit unsupported exit for VSIX CMS/PKCS#7 signature verification. It
//!   refuses with `SignatureUnsupported` because no CMS/PKCS#7 verifier exists
//!   in this crate's dependencies; callers that require a verified signature
//!   get a named error instead of a silent pass.
//! - `UninstallExtension::Fn(<InstallDir>) -> Result<(), InstallError::Enum>`:
//!   recursively deletes the install directory; `Ok` when already absent.
//! - `ReadFullManifest::Fn(<VSIXPath>) -> Result<Value, InstallError::Enum>`:
//!   reads and parses `extension/package.json` without extracting or resolving
//!   NLS.
//! - `HealExecutableBits::Fn(<InstalledAt>)` (Unix): promotes executable bits
//!   on files matching the bin-segment or executable-magic heuristic, skipping
//!   `node_modules`; errors are swallowed.
//! - Refuses a missing source with `InstallError::Enum::SourceMissing`,
//!   archive, manifest or field failures with `ArchiveRead`/`ManifestMissing`/
//!   `ManifestFieldMissing`, an unsafe publisher/name/version field with
//!   `ManifestFieldInvalid`, IO failures with `FilesystemIO` (mechanism:
//!   `Result`/`map_err`), and zip-slip entries with `ArchiveRead`.
//!
//! ## Limits
//!
//! - Does not verify a VSIX signature or checksum, and does not resolve NLS
//!   placeholders in the manifest. `Verify_SHA256::Fn` is a hook the install
//!   callers run when gallery metadata or an install request carries a digest;
//!   `InstallVSIX::Fn` itself does not know the expected digest. Signature
//!   verification is not implemented (no CMS/PKCS#7 verifier is available in
//!   this crate's dependencies); `Verify_Signature::Fn` is the explicit refusal
//!   a caller uses when it must verify one.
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

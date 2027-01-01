//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall: `extensions:install` handler
//!
//! ## Contract
//!
//! - `Fn::Fn(ApplicationHandle, Runtime, Args) -> Result<Value, String>`:
//!   installs the local `.vsix` named by `Args[0]` into the user extension
//!   directory, records it in `ScannedExtensions`, bumps the `getInstalled`
//!   scan generation, notifies Cocoon of the delta, emits
//!   `sky://extensions/installed` and answers the `ILocalExtension` envelope.
//! - When `Args[0]` is not a `.vsix` path but a gallery identifier
//!   (`publisher.name` string or `{id, version, targetPlatform}` object), the
//!   VSIX is resolved and downloaded through `ExtensionManagement::Gallery::
//!   Download` into the extension cache and the downloaded path runs through
//!   the same `VSIXInstaller::InstallVSIX` pipeline and post-install steps.
//! - `MUST` return the envelope with a `$mid: 1` location built by
//!   `URIFromFilePath`.
//! - When the scanner already knows a different version of the identifier under
//!   the user extension root, that old directory is removed after the new
//!   version is installed (best effort); a built-in or out-of-root location is
//!   never removed.
//! - Refuses a missing/non-file argument that is not a gallery identifier or a
//!   non-`.vsix` path that is not a gallery identifier with a `null` no-op, and
//!   gallery-download, join/install failures with error strings (mechanism:
//!   `Result`, `match`).
//!
//! ## Limits
//!
//! - Gallery downloads come from the registry through
//!   `Gallery::Download_With_Options`, which verifies a published SHA-256 when
//!   the registry metadata carries one, verifies a registry-published signature
//!   archive against the staged VSIX unless the options carry
//!   `donotVerifySignature: true`/`verifySignature: false`, and leaves the
//!   cached VSIX under `<FiddeeRoot>/cache/extensions/`. An install argument
//!   object carrying a `sha256`/`checksum`/`hash` digest is verified against
//!   the local VSIX with `VSIXInstaller::Verify_SHA256` before extraction.
//! - Signature verification is opt-in and caller-supplied. An install argument
//!   object (in `Args[0]` or the options object `Args[1]`) may carry
//!   `signatureArchivePath`/`signatureArchive` (camelCase or PascalCase) with
//!   the path of the detached `.signature.zip`. When supplied, the resolved
//!   VSIX (local or gallery-downloaded) is checked before extraction through
//!   `VSIXInstaller::Verify_Signature_Archive::Fn(&VSIXPath, &ArchivePath)`;
//!   when `requireTrusted` (camelCase or PascalCase) is also true the strict
//!   `Verify_Signature_Archive::Require_Trusted::Fn` is used instead. A
//!   verification request without a usable archive (`verifySignature`,
//!   `signatureVerification`, `requireSignature` or `requireTrusted` true, or a
//!   non-empty legacy `signature` field) runs the single-path
//!   `VSIXInstaller::Verify_Signature::Fn(&VSIXPath)`, which refuses an
//!   existing VSIX with the actionable `SignatureArchiveRequired` error instead
//!   of a silent pass. With neither a flag nor an archive the install behaviour
//!   is unchanged.
//! - Every new `InstallError` signature variant (`SignatureArchiveRequired`,
//!   `SignatureArchiveInvalid`, `SignatureManifestMissing`/`Invalid`,
//!   `SignatureMissing`/`Invalid`/`Unsupported`/`PackageMismatch`/
//!   `EntryMissing`/ `EntryTampered`/`EntryUnlisted`/`Untrusted`) is mapped by
//!   `Signature_Error_Message::Fn` (and `Install_Error_Message::Fn` for the
//!   install step) to an `Err(String)` carrying the error detail plus an
//!   actionable hint; none is treated as success.
//! - The `targetPlatform` field of an identifier object
//!   (`properties.targetPlatform` or a top-level `targetPlatform`) selects the
//!   platform-specific asset through `Gallery::Download_With_Options`; an
//!   absent value selects the host platform. The selected platform is passed to
//!   `VSIXInstaller::InstallVSIX_WithPlatform` so the install directory and
//!   returned description carry it.
//! - Emit failures are logged and do not fail the install.
//!
//! - An explicitly supplied `.signature.zip` is caller-supplied and is not
//!   matched to a registry-published digest; a gallery download also fetches
//!   and verifies the registry-published archive for integrity (see `Gallery`).
//!   `Verify_Signature_Archive::Fn` proves the package matches a manifest
//!   signed by the embedded key; `requireTrusted` additionally requires the
//!   signer certificate to be inside its validity window and its SHA-256 to
//!   match an operator-configured pin (`LAND_EXTENSION_TRUST_ANCHOR_SHA256` or
//!   product.json `extensionsGallery.trustedSignerSHA256`). With no pins
//!   configured it stays fail-closed with `SignatureUntrusted`. A pin is a
//!   leaf-certificate anchor, not a certificate-chain, revocation, timestamp or
//!   Microsoft root policy. ECDSA, RSA-PSS, SHA-1 and multi-signer CMS
//!   structures are refused as `SignatureUnsupported`.
//! - The workbench's `InstallOptions` (`Args[1]`: `profileLocation`,
//!   `operation`, `pinned`, `isMachineScoped`, `isApplicationScoped`,
//!   `preRelease`, `installPreReleaseVersion`, `installGivenVersion`) are
//!   applied by `Commit_Install` through `Install_Options`: the metadata is
//!   persisted for the base and profile-scoped entries and overlaid on the
//!   returned description, the completed-install event echoes the
//!   `profileLocation` and `operation` (`2` Install, `3` Update, `4` Migrate),
//!   and a gallery install records `source: "gallery"`.
//! - The archive path is read only from `Args[0]` and the options object
//!   `Args[1]`; it is not accepted as a bare positional argument, and an
//!   empty/blank archive path is refused through the single-path check rather
//!   than silently skipped.
//!
//! Implementation detail: `Gallery_Target::Fn`, `Expected_Checksum::Fn`,
//! `Signature_Archive_Path::Fn`, `Requires_Trusted_Signer::Fn`,
//! `Requests_Signature_Verification::Fn`, `Signature_Plan::Fn`,
//! `Signature_Error_Message::Fn` and `Install_Error_Message::Fn` are private
//! helpers used only by `Fn::Fn`.
//! Test harness: `Test` proves signature requests, archive-path parsing and
//! the skip/single-path/archive/require-trusted decision, and that every new
//! `InstallError` signature variant maps to a clear non-success error string.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Gallery_Target;

pub mod Expected_Checksum;

pub mod Requests_Signature_Verification;

pub mod Signature_Archive_Path;

pub mod Requires_Trusted_Signer;

pub mod Signature_Plan;

pub mod Signature_Error_Message;

pub mod Install_Error_Message;

/// Reads and persists the install options (`operation`, `profileLocation`,
/// pinned/scoped/pre-release metadata) the workbench sends with an install.
pub mod Install_Options;

pub mod Fn;

#[cfg(test)]
mod Test;

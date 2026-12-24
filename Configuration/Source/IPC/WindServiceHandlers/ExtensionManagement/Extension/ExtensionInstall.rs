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
//!   the registry metadata carries one and leaves the cached VSIX under
//!   `<FiddeeRoot>/cache/extensions/`. An install argument object carrying a
//!   `sha256`/`checksum`/`hash` digest is verified against the local VSIX with
//!   `VSIXInstaller::Verify_SHA256` before extraction. Signature verification
//!   is not implemented: an argument object that requests it
//!   (`verifySignature`/`signatureVerification` true, or a non-empty
//!   `signature` field) is refused through `VSIXInstaller::Verify_Signature`
//!   with an explicit unsupported error instead of a silent pass.
//! - The `targetPlatform` field of an identifier object
//!   (`properties.targetPlatform` or a top-level `targetPlatform`) selects the
//!   platform-specific asset through `Gallery::Download_With_Options`; an
//!   absent value selects the host platform. The selected platform is passed to
//!   `VSIXInstaller::InstallVSIX_WithPlatform` so the install directory and
//!   returned description carry it.
//! - Emit failures are logged and do not fail the install.
//!
//! Implementation detail: `Gallery_Target::Fn`, `Expected_Checksum::Fn` and
//! `Requests_Signature_Verification::Fn` are private helpers used only by
//! `Fn::Fn`.
//! Test harness: `Test` proves signature requests are recognised from either
//! flag or a non-empty signature field.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Gallery_Target;

pub mod Expected_Checksum;

pub mod Requests_Signature_Verification;

pub mod Fn;

#[cfg(test)]
mod Test;

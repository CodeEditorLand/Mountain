//! # LibraryMountain::ExtensionManagement::Scanner: extension discovery
//!
//! ## Contract
//!
//! - `Scan::Directory::ScanDirectoryForExtensions::Fn(<ApplicationHandle>,
//!   <DirectoryPath>, <Persisted>) -> Result<Vec<ExtensionDescriptionStateDTO>,
//!   Error_Common::Enum>`: scans subdirectories for `package.json`, resolves
//!   NLS placeholders through `Common::Localization::Resolver` (generated
//!   bundles for covered built-ins, installed `package.nls.json` overlaid with
//!   `package.nls.<locale>.json` for the current display locale(s) otherwise),
//!   projects every manifest-derived DTO field from one
//!   `Hosted::ExtensionManifest::Parse::Fn` snapshot (never deserialising the
//!   raw manifest into the DTO again), stamps `ExtensionLocation` and
//!   `Identifier`, sets `IsBuiltin =
//!   !Scan::Directory::IsUserExtensionScanPath::Fn`, persists `TargetPlatform`
//!   from the manifest's `__metadata.targetPlatform` or the
//!   `<id>-<version>-<platform>` folder suffix, overlays persisted extension
//!   metadata from the caller's one per-pass snapshot (`pinned`, `preRelease`,
//!   ...), heals user-path executable bits on Unix, and skips denied/test-only
//!   directories.
//! - `Scan::Directory::IsUserExtensionScanPath::Fn(<DirectoryPath>) -> bool`:
//!   true only for a `Lodge` override, `<FiddeeRoot>/extensions` or legacy
//!   `~/.land/extensions`.
//! - `MUST` return one entry per case-insensitive identifier, keeping the
//!   highest version when a directory holds two versions of one extension, and
//!   sort the result by identifier (mechanism: `BBTreeMap` +
//!   `Hosted::ExtensionCompatibility::Version::Compare_Version::Fn`).
//! - Refuses a missing directory, stat/read failure or unparseable manifest
//!   JSON by skipping with a warning (mechanism: `Result`/`match`); a parsed
//!   manifest is normalised through `Hosted::ExtensionManifest::Parse::Fn`,
//!   whose lenient fallbacks own field-shape tolerance. Configuration defaults
//!   are not collected here: the single generated `Land.ConfigurationModel/1`
//!   model owns them.
//!
//! ## Limits
//!
//! - Never returns `Err` for a missing directory, stat failure or read failure;
//!   it returns `Ok(Vec::new())`.
//! - NLS resolution is best-effort; unresolved placeholders stay literal.
//!   Locale bundles are tried from `VSCODE_NLS_CONFIG.locale`, `VSLANG`,
//!   `LC_ALL`, `LC_MESSAGES` and `LANG` (English is the default bundle).
//! - Later extensions overwrite earlier defaults for the same dotted key.
//! - Denies the top-level directory names in
//!   `Common::Probe::ExtensionScan::Deny::DenyList::Const`, hidden
//!   dot-directories (staging and backup leftovers from an interrupted
//!   install), and the test-only extensions in
//!   `Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const` unless the
//!   `Test` switch is enabled (`1` or `true`).
//! - Reads the `Test` and `Lodge` environment keys and the `extensions` /
//!   `.land` path segments from
//!   `Common::Probe::ExtensionScan::{Deny,Environment,Path,Policy}`, never
//!   re-lists.

/// Directory scanning, classification and platform detection.
pub mod Scan;

/// Runtime NLS resolution through `Common::Localization::Resolver`.
pub mod NLS;

#[cfg(test)]
mod Test;

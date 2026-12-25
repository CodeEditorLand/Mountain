//! # LibraryMountain::ExtensionManagement::Scanner: extension discovery
//!
//! ## Contract
//!
//! - `Scan::Directory::ScanDirectoryForExtensions::Fn(<ApplicationHandle>,
//!   <DirectoryPath>) -> Result<Vec<ExtensionDescriptionStateDTO>,
//!   Error_Common::Enum>`: scans subdirectories for `package.json`, resolves
//!   NLS placeholders from `package.nls.json` overlaid with
//!   `package.nls.<locale>.json` for the current display locale(s), stamps
//!   `ExtensionLocation` and `Identifier`, sets `IsBuiltin =
//!   !Scan::Directory::IsUserExtensionScanPath::Fn`, persists `TargetPlatform`
//!   from the manifest's `__metadata.targetPlatform` or the
//!   `<id>-<version>-<platform>` folder suffix, overlays persisted extension
//!   metadata (`pinned`, `preRelease`, ...), heals user-path executable bits on
//!   Unix, and skips denied/test-only directories.
//! - `Scan::Directory::IsUserExtensionScanPath::Fn(<DirectoryPath>) -> bool`:
//!   true only for a `Lodge` override, `<FiddeeRoot>/extensions` or legacy
//!   `~/.land/extensions`.
//! - `Configuration::CollectDefaultConfigurations::Fn(<State>) -> Result<Value,
//!   Error_Common::Enum>`: merges every scanned extension's
//!   `contributes.configuration.properties` defaults into one map, flattening
//!   nested `properties` to dotted paths.
//! - `MUST` return one entry per case-insensitive identifier, keeping the
//!   highest version when a directory holds two versions of one extension, and
//!   sort the result by identifier (mechanism: `BTreeMap` +
//!   `Gallery::Platform::Version::Compare_Version::Fn`).
//! - Refuses a missing directory, stat/read failure or invalid manifest by
//!   skipping with a warning (mechanism: `Result`/`match`), and a circular
//!   configuration reference with `Error_Common::Enum::Unknown` (mechanism:
//!   `Result` from `Configuration::ProcessConfigurationProperties::Fn`).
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

/// NLS bundle loading and placeholder resolution.
pub mod Nls;

/// Default configuration collection across scanned extensions.
pub mod Configuration;

//! # LibraryMountain::ExtensionManagement::CLI: headless extension management
//!
//! ## Contract
//!
//! - `Scan::Fn(<Root>) -> Vec<Row>`: lists the installed user extension
//!   directories under the user extensions root through the shared
//!   `VSIXInstaller::Install::BuildDescription` manifest projection.
//! - `List::Fn(<Root>, <ShowVersions>, <Category>) -> Result<Vec<String>,
//!   String>`: formats installed user extensions one per line (`id` or
//!   `id@version`, sorted by identifier, optionally filtered by category).
//! - `Install::Fn(<Specs>, <Root>, <PreRelease>, <Force>).await`: installs each
//!   `.vsix` path through `VSIXInstaller::Install::InstallVSIX_WithPlatform`
//!   and each `publisher.name[@version]` through the gallery download owner
//!   (`Gallery::API::Download::Download_With_Options`) before the same install
//!   owner, persists install metadata through
//!   `Enablement::Metadata::Record::Merge_Profile`, and reports one line per
//!   spec.
//! - `Uninstall::Fn(<Specs>, <Root>) -> Result<Vec<String>, String>`: resolves
//!   each identifier (or the identifier inside a `.vsix` path) to its installed
//!   directory and removes it through
//!   `VSIXInstaller::Install::UninstallExtension`, dropping its persisted
//!   metadata through `Enablement::Metadata::Record::Remove`.
//! - `Update::Fn(<Root>).await -> Result<Vec<String>, String>`: queries the
//!   gallery's latest compatible version for every installed user extension
//!   (`Gallery::API::Query::Query_Latest_Options`) and installs every newer
//!   version through `Install::Fn`.
//! - `Run::Fn(<CLIExtensionOutcomeRow>).await -> Result<(), String>`:
//!   dispatches the one chosen `Extension` verb action and prints its lines.
//! - `MUST` resolve every install/uninstall root through the single owner
//!   `Extension::UserExtensionDirectory::Fn` so `--extensions-dir`, `Lodge` and
//!   the default Fiddee root agree with the boot scanner.
//!
//! ## Limits
//!
//! - Operates without the Tauri app, application state or extension host, so it
//!   does not bump the running instance's scan generation or notify Cocoon; the
//!   next launch's boot scan sees the change (the CLI exits before any window).
//! - Lists user-installed extensions only (VS Code's `ExtensionType.User`
//!   list); built-ins are not listed.
//! - Does not fetch or verify a detached VSIX signature archive; a gallery
//!   download verifies the registry-published SHA-256 inside the download
//!   owner.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Discover installed user extensions under the user extensions root.
pub mod Scan;

/// List installed user extensions.
pub mod List;

/// Install extensions from a `.vsix` path or a gallery identifier.
pub mod Install;

/// Uninstall installed extensions.
pub mod Uninstall;

/// Update installed extensions from the gallery.
pub mod Update;

/// Dispatch the chosen extension-management action.
pub mod Run;

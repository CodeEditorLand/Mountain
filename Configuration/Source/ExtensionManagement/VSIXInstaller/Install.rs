//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install: VSIX installation
//!
//! ## Contract
//!
//! - `InstallVSIX::Fn`: installs a VSIX under an install root.
//! - `InstallVSIX_WithPlatform::Fn`: platform-specific install.
//! - `UninstallExtension::Fn`: removes an install directory.
//! - `HealExecutableBits::Fn` (Unix): promotes executable bits on an existing
//!   install.
//! - `BuildDescription::Fn`: projects an installed manifest into a description
//!   through the shared `Hosted::ExtensionManifest` owner.
//! - `CreateParent::Fn`: creates the install path's parent directory.
//! - `SweepStaleSiblings::Fn`: removes stale hidden staging/backup leftovers
//!   for one installed base name.
//! - `Remove_Path::Fn`: removes a staging/backup sibling that is a directory or
//!   a regular file (best effort).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Installs a VSIX under an install root.
pub mod InstallVSIX;

/// Installs a platform-specific VSIX.
pub mod InstallVSIX_WithPlatform;

/// Removes an install directory.
pub mod UninstallExtension;

/// Heals executable bits on an existing install (Unix).
pub mod HealExecutableBits;

/// Builds a description from an installed manifest through the shared
/// `Hosted::ExtensionManifest` projection.
pub mod BuildDescription;

/// Creates the parent directory of the install path.
pub mod CreateParent;

/// Removes stale hidden staging/backup siblings.
pub mod SweepStaleSiblings;

/// Removes a staging/backup sibling that is a directory or a regular file.
pub mod Remove_Path;

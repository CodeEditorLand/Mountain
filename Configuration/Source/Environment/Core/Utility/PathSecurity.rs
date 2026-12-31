//! # LibraryMountain::Environment::Core::Utility::PathSecurity: workspace path access validation
//!
//! ## Contract
//!
//! - `Fn(<ApplicationState>, <PathToCheck>) -> Result<(), Error_Common::Enum>`:
//!   allows trusted system paths and registered extension scan roots, refuses
//!   an untrusted workspace, allows any path when no workspace folder is
//!   registered, and otherwise requires the path to be a descendant of a
//!   registered folder (raw or canonical comparison).
//! - Refuses an empty path, an untrusted workspace, or a path outside the
//!   registered folders with `Error_Common::Enum::FileSystemPermissionDenied`
//!   (mechanism: `Result`/`match`).
//! - `MUST` read every trusted-system list from the `Common::Probe` policy
//!   tables (`Bundle`, `OSInfo`, `Root`, `Scratch`, `Segment`, `ToolState`),
//!   never re-list (mechanism: `IsTrustedSystemPath` iterates those tables).
//!
//! ## Limits
//!
//! - Canonicalisation is best-effort; on failure the raw path is compared.
//! - Allows every path when the workspace is trusted but no folder is
//!   registered.
//! - The trusted-system allow-list is environment and path-segment based; it
//!   does not resolve symlinks beyond best-effort canonicalisation, and its
//!   rows live in `Common::Probe`.

/// Fn.
pub mod Fn;

/// IsTrustedSystemPath.
pub mod IsTrustedSystemPath;

/// IsRegisteredExtensionScanPath.
pub mod IsRegisteredExtensionScanPath;

/// ContainsLandEditorSegment.
pub mod ContainsLandEditorSegment;

/// ContainsPathSegments.
pub mod ContainsPathSegments;

use std::path::{Path, PathBuf};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};

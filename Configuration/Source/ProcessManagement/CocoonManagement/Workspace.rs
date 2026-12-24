//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace: workspace events and restore
//!
//! ## Contract
//!
//! - Declares the workspace helpers:
//!   `FindMatchingWorkSpaceContainsPatterns`, `FireWorkSpaceContainsEvents`,
//!   `PatternMatchesAnyEntry`, `RestoreWebviewPanels`, `SeedOpenDocuments`,
//!   `SegmentMatch` and `SingleSegmentMatch`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

/// Finds `workspaceContains:` patterns matched by a workspace folder.
pub mod FindMatchingWorkSpaceContainsPatterns;

/// Fires `workspaceContains:` activation events from scanned manifests.
pub mod FireWorkSpaceContainsEvents;

/// Matches a `workspaceContains:` pattern against relative entries.
pub mod PatternMatchesAnyEntry;

/// Restores persisted webview panels after reload.
pub mod RestoreWebviewPanels;

/// Seeds Cocoon with already-open documents.
pub mod SeedOpenDocuments;

/// Matches path segments against a `workspaceContains:` pattern.
pub mod SegmentMatch;

/// Matches one path segment against a glob fragment.
pub mod SingleSegmentMatch;

//! # LibraryMountain::IPC::AdvancedFeatures::CollaborationPermissions: per-session capability flags for realtime collaboration
//!
//! ## Contract
//!
//! - `AdvancedFeaturesCollaborationPermissions`: the four per-session
//!   capability flags (`can_edit`, `can_view`, `can_comment`, `can_share`)
//!   carried by a `CollaborationSession::AdvancedFeaturesCollaborationSession`.
//!
//! ## Limits
//!
//! - Plain data: no flag is checked or enforced by this module.

/// Per-session capability flags for realtime collaboration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedFeaturesCollaborationPermissions {
	/// Whether the session may edit documents.
	pub can_edit: bool,

	/// Whether the session may view documents.
	pub can_view: bool,

	/// Whether the session may comment on documents.
	pub can_comment: bool,

	/// Whether the session may share the collaboration session.
	pub can_share: bool,
}

use serde::{Deserialize, Serialize};

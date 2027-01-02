//! # LibraryMountain::IPC::AdvancedFeatures::CollaborationSession: one realtime collaboration session
//!
//! ## Contract
//!
//! - `AdvancedFeaturesCollaborationSession`: a realtime collaboration session
//!   record holding `session_id`, `participants`, `active_documents`, the
//!   `last_activity` UNIX-second tick and the session's `permissions`.
//!
//! ## Limits
//!
//! - Plain data: the session map and idle pruning live in `Features`.

/// One realtime collaboration session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedFeaturesCollaborationSession {
	/// Identifier the session is registered under.
	pub session_id: String,

	/// Participants currently attached to the session.
	pub participants: Vec<String>,

	/// Document URIs the session has open.
	pub active_documents: Vec<String>,

	/// UNIX timestamp, in seconds, of the last recorded activity.
	pub last_activity: u64,

	/// Capability flags granted to the session.
	pub permissions:
		CollaborationPermissions::AdvancedFeaturesCollaborationPermissions,
}

use serde::{Deserialize, Serialize};

use crate::IPC::AdvancedFeatures::CollaborationPermissions;

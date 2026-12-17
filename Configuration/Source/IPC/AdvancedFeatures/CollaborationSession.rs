//! # Mountain::IPC::AdvancedFeatures::CollaborationSession
//!
//! ## What this is
//!
//! Realtime collaboration session record: `session_id`, participant list,
//! active document URIs, last activity tick and permission slot.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

use crate::IPC::AdvancedFeatures::CollaborationPermissions;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub session_id:String,

	pub participants:Vec<String>,

	pub active_documents:Vec<String>,

	pub last_activity:u64,

	pub permissions:CollaborationPermissions::Struct,
}

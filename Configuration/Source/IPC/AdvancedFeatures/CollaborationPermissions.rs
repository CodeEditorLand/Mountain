//! # Mountain::IPC::AdvancedFeatures::CollaborationPermissions
//!
//! ## What this is
//!
//! Per-session capability flags for realtime collaboration: the four bits
//! (`can_edit`, `can_view`, `can_comment`, `can_share`) gate actions on a
//! `CollaborationSession::Struct`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub can_edit:bool,

	pub can_view:bool,

	pub can_comment:bool,

	pub can_share:bool,
}

//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Registry: in-memory profile registry

#[path = "Registry/New.rs"]
mod New;

#[path = "Registry/List.rs"]
mod List;

/// In-memory profile registry: profiles by id plus workspace associations.
pub(super) struct UserDataProfilesRegistryRow {
	pub(super) Profiles: BBTreeMap<String, Value>,

	/// Profile ids in insertion order (lists `Profiles`).
	pub(super) Order: Vec<String>,

	pub(super) Workspace_Profiles: BBTreeMap<String, String>,

	pub(super) Transient: Vec<String>,
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

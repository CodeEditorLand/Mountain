//! # MountainComposition::Tauri::Asset_Proactor::Session::Actor_Slot: shared actor-handle slot used by startup and shutdown

/// Shared slot holding the session actor handle once the actor has spawned.
pub(in crate::Tauri::Asset_Proactor) type Type =
	Arc<Mutex<Option<ReactorHandle<Command>>>>;

use std::sync::{Arc, Mutex};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;

use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
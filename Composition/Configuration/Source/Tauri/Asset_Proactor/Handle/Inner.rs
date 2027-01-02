//! # MountainComposition::Tauri::Asset_Proactor::Handle::Inner: actor port and published view shared by handle clones

pub(in crate::Tauri::Asset_Proactor) struct Struct {
	pub(in crate::Tauri::Asset_Proactor) Actor: ReactorHandle<Command>,

	pub(in crate::Tauri::Asset_Proactor) View: Latest<Arc<Snapshot>>,
}

pub mod ImplDrop;

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Latest::Latest;

use crate::Tauri::Asset_Proactor::{
	Protocol::Command::Enum as Command,
	View::Snapshot::Struct as Snapshot,
};
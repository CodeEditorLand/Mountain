//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::ReplayStatusBarEntries: replays every active status bar entry to the extension host

/// Replays every active status bar entry to the extension host.
pub(crate) async fn Fn(env: &MountainEnvironment) {
	let Items: Vec<Value> = env
		.ApplicationState
		.Feature
		.Markers
		.GetStatusBarItems()
		.values()
		.map(StaticEntryDTOOf)
		.collect();

	SendStaticEntries::Fn(env, Items).await;
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	StatusBar::DTO::StatusBarDTORow,
};
use serde_json::{Value, json};
use tauri::Emitter;

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	SendStaticEntries,
	StaticEntryDTOOf::Fn as StaticEntryDTOOf,
};
use crate::dev_log;

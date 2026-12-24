//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::ReplayStatusBarEntries: fn

/// Replays every active status bar entry to the extension host.
pub(crate) async fn Fn(env:&MountainEnvironment) {
	let Items:Vec<Value> = env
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
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	StatusBar::DTO::Struct,
};
use serde_json::{Value, json};
use tauri::Emitter;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
use super::SendStaticEntries;
use super::StaticEntryDTOOf::Fn as StaticEntryDTOOf;

//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::StaticEntryDTOOf: fn

/// Builds the generated `StatusBarItemDTO` shape the ext host's static-entry
/// map stores (`entryId`, `alignLeft`, ...).
pub(crate) fn Fn(entry:&Struct) -> Value {

	let mut StatusBarItem = json!({
		"accessibilityInformation": entry.AccessibilityInformation.clone(),
		"alignLeft": entry.IsAlignedLeft,
		"command": CommandIDOf::Fn(&entry.Command),
		"entryId": entry.EntryIdentifier.clone(),
		"name": entry.Name.clone().unwrap_or_default(),
		"priority": entry.Priority,
		"text": entry.Text.clone(),
		"tooltip": TooltipTextOf::Fn(&entry.Tooltip),
	});

	if let Some(Object) = StatusBarItem.as_object_mut() {
		Object.retain(|_, Value_| !Value_.is_null());
	}

	StatusBarItem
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

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	CommandIDOf,
	TooltipTextOf,
};

use crate::dev_log;

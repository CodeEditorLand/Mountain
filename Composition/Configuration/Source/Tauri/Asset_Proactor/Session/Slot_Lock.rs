//! # MountainComposition::Tauri::Asset_Proactor::Session::Slot_Lock: poison-tolerant lock of the shared actor-handle slot

pub(in crate::Tauri::Asset_Proactor) fn Fn(
	Slot: &Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {
	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

use std::sync::Mutex;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;

use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Window::Set_Window_Folder_Location::Fn: Set_Window_Folder_Location

/// `nativeHost:setWindowFolderLocation(location, options?)`: records the
/// window's folder location in the process-local map; a null location clears
/// it.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	let Key = super::Window_Key::Fn(Arguments);

	let Payload = super::Window_Payload::Fn(Arguments);

	let mut Guard = super::super::State::Lock_Map::Fn(
		super::super::State::Window_Folder_Locations::Fn(),
	);

	if Payload.is_null() {
		Guard.remove(&Key);
	} else {
		Guard.insert(Key, Payload);
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("NativeHost:HostMisc"),
	)
}

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };

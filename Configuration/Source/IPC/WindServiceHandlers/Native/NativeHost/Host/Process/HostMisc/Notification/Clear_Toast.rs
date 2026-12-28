//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Notification::Clear_Toast::Fn: Clear_Toast

/// `nativeHost:clearToast(id)`: forgets one live toast id.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	let ID = ArgString(Arguments, 0);

	let mut Guard = match super::super::State::Live_Toasts::Fn().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.retain(|Known| Known != &ID);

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

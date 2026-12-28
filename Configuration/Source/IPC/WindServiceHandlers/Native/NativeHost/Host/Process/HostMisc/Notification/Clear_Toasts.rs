//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Notification::Clear_Toasts::Fn: Clear_Toasts

/// `nativeHost:clearToasts`: forgets every live toast id.
pub fn Fn() -> Result<Value, String> {

	let mut Guard = match super::super::State::Live_Toasts::Fn().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.clear();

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

//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Zip::Cancel_Zip_File::Fn: Cancel_Zip_File

/// `nativeHost:cancelZipFile(operationId)`: zips are written synchronously,
/// so there is nothing in flight to cancel.
pub fn Fn() -> Result<Value, String> {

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

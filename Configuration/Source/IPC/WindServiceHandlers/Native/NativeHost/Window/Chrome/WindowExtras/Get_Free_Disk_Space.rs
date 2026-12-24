//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Get_Free_Disk_Space::Fn: Get_Free_Disk_Space
//!

/// `nativeHost:getFreeDiskSpace(path)`: available bytes on the disk holding
/// `path` (the longest matching mount point), or `0` when none matches.
/// An empty path matches every disk.
///
/// # Errors
///
/// Returns `Err` when `sysinfo` cannot list disks.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let Path = ArgString(Arguments, 0);

	let Disks = sysinfo::Disks::new_with_refreshed_list()
		.map_err(|Error| format!("disks: {Error}"))?;

	let mut Best:Option<(usize, u64)> = None;

	for Disk in &Disks {
		let Mount = Disk.mount_point().to_string_lossy().to_string();

		if Path.is_empty() || Path.starts_with(&Mount) {
			let Length = Mount.len();

			match Best {
				Some((Known, _)) if Known >= Length => {},

				_ => {
					Best = Some((Length, Disk.available_space()));
				},
			}
		}
	}

	Ok(json!(Best.map(|(_, Space)| Space).unwrap_or(0)))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};

//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Scutil_Proxy_Fields::Fn: Scutil_Proxy_Fields
//!

/// Parses `scutil --proxy` output into `Key -> Value` rows
/// (`HTTPEnable : 1` -> `("HTTPEnable", "1")`).
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Text:&str,
) -> std::collections::BTreeMap<String, String> {
	let mut Fields = std::collections::BTreeMap::new();

	for Line in Text.lines() {
		let Some((Key, Value_)) = Line.split_once(':') else {
			continue;
		};

		let Key = Key.trim().to_string();

		let Value_ = Value_.trim().to_string();

		if !Key.is_empty() {
			Fields.insert(Key, Value_);
		}
	}

	Fields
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

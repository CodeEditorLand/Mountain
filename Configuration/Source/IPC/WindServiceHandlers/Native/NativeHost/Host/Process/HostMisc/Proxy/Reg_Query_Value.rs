//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Reg_Query_Value::Fn: Reg_Query_Value
//!

/// The string value `Name` of a `reg query` output, when its type is
/// `REG_SZ` or `REG_EXPAND_SZ`.
#[cfg(windows)]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(Text:&str, Name:&str) -> Option<String> {
	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some((Left, Right)) = Trimmed.split_once("REG_") else {
			continue;
		};

		let ValueName = Left.trim_end();

		if !ValueName.eq_ignore_ascii_case(Name) {
			continue;
		}

		let TypeEnd = Right.find(char::is_whitespace).unwrap_or(Right.len());

		let Kind = &Right[..TypeEnd];

		if !matches!(Kind, "SZ" | "EXPAND_SZ") {
			return None;
		}

		return Some(Right[TypeEnd..].trim_start().to_string());
	}

	None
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

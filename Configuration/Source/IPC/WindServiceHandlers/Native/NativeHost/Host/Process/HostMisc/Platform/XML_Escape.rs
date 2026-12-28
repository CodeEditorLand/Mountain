//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Platform::XML_Escape::Fn: XML_Escape

/// Escapes text for an XML text node through `Hosted::Escape::XML`, the one
/// XML predefined-entity escaper shared by every Element.
#[cfg(windows)]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	Text:&str,
) -> String {

	Hosted::Escape::XML::Fn(Text)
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

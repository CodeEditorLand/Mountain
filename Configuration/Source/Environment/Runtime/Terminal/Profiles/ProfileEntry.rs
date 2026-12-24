//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::ProfileEntry: leaf

use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use crate::dev_log;

use super::super::Types::ResolvedProfile::Struct as ResolvedProfile;
use super::StringArrayOf::Fn as StringArrayOf;
/// Reads one named entry from `terminal.integrated.profiles.<platform>`.
pub(in crate::Environment::Runtime::Terminal) fn Fn(Profiles:Option<&Value>, Name:&str) -> Option<ResolvedProfile> {
	let Entry = Profiles?.as_object()?.get(Name)?;

	if Entry.is_null() {
		return None;
	}

	if let Some(Path) = Entry.as_str() {
		if !Path.is_empty() {
			return Some(ResolvedProfile {
				Args:Vec::new(),
				Name:Name.to_string(),
				Path:Path.to_string(),
			});
		}
	}

	let Path = Entry.get("path").and_then(Value::as_str)?;

	if Path.is_empty() {
		return None;
	}

	Some(ResolvedProfile {
		Args:StringArrayOf(Entry.get("args")),
		Name:Name.to_string(),
		Path:Path.to_string(),
	})
}

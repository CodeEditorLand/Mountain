//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Is_Engine_Compatible_At: Is_Engine_Compatible_At

/// `Is_Engine_Compatible` with a product date for `notBefore` engine suffixes.
pub fn Fn(
	Engines:&Value,

	ProductVersion:&str,

	ProductDate:Option<&str>,
) -> bool {

	let Product = ProductVersion.trim();

	if Product.is_empty() {
		return true;
	}

	let Range = Engines
		.get("vscode")
		.and_then(Value::as_str)
		.or_else(|| Engines.as_str())
		.map(str::trim)
		.unwrap_or("*");

	if Range.is_empty() {
		return true;
	}

	Engine_Range_Allows_At::Fn(Range, Product, ProductDate)
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

use crate::ExtensionManagement::Gallery::Platform::Engine::Engine_Range_Allows_At;

//! # Mountain::IPC::WindServiceHandlers::Update::QuitAndInstall
//!
//! ## What this is
//!
//! Wire method `update:quitAndInstall`: opens the newest downloaded installer
//! from the update cache (the same hand-off `ApplyUpdate` performs) and
//! answers `null`; the platform installer closes the running app itself.
//!
//! ## What it refuses
//!
//! - No downloaded installer in the cache: an error naming the cache
//!   directory, never a silent quit.

use serde_json::Value;

use super::Shared::{Cache_Directory, Cached_Installer, Is_Cached};

pub async fn Fn() -> Result<Value, String> {
	let Installer = Cached_Installer().ok_or_else(|| {
		format!(
			"update: no downloaded installer in {}",
			Cache_Directory().display()
		)
	})?;

	if !Is_Cached(&Installer) {
		return Err(format!(
			"update: {} is outside the update cache",
			Installer.display()
		));
	}

	open::that_detached(&Installer).map_err(|Error| {
		format!(
			"update: opening {} failed: {Error}",
			Installer.display()
		)
	})?;

	Ok(Value::Null)
}

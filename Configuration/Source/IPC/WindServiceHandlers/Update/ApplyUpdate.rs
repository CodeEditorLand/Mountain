//! # Mountain::IPC::WindServiceHandlers::Update::ApplyUpdate
//!
//! ## What this is
//!
//! Wire method `update:applyUpdate`: opens the newest downloaded installer
//! from `~/.fcd/cache/updates/` with the platform opener so the user
//! completes the install, and answers `null`.
//!
//! ## What it refuses
//!
//! - No downloaded installer in the cache: an error naming the cache
//!   directory, never a claimed update.
//! - A path outside the update cache: refused, so this never opens an
//!   arbitrary file.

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

//! # Mountain::IPC::WindServiceHandlers::Utilities::UserdataDir::Ensure
//!
//! ## What this is
//!
//! First-access scaffolding: idempotently (atomic `Initialized` flag) creates
//! the userdata directories (`User`, `globalStorage`, profiles, snippets,
//! prompts, cacheHome, logs, workspaceStorage, cached defaults) and default
//! files (`settings.json` `{}`, `keybindings.json` `[]`, `tasks.json`,
//! `extensions.json`, `mcp.json`).
//!
//! ## What it refuses
//!
//! - Nothing locally: per-directory/file failures are logged; existing files
//!   are left untouched.

use crate::dev_log;

pub fn Fn() {
	if super::Initialized::Const
		.swap(true, std::sync::atomic::Ordering::Relaxed)
	{
		return;
	}

	let Base = super::Get::Fn();

	let Dirs = [
		format!("{}/User", Base),
		format!("{}/User/globalStorage", Base),
		format!("{}/User/profiles/__default__profile__", Base),
		format!("{}/User/snippets", Base),
		format!("{}/User/prompts", Base),
		format!("{}/User/cacheHome", Base),
		format!("{}/logs", Base),
		format!("{}/User/workspaceStorage", Base),
		format!(
			"{}/CachedConfigurations/defaults/\
			 __default__profile__-configurationDefaultsOverrides",
			Base
		),
	];

	for Directory in &Dirs {
		match std::fs::create_dir_all(Directory) {
			Err(E) => {
				dev_log!(
					"lifecycle",
					"Failed to create userdata dir {}: {}",
					Directory,
					E
				);
			},

			Ok(_) => {},
		}
	}

	let DefaultFiles = [
		(format!("{}/User/settings.json", Base), "{}"),
		(format!("{}/User/keybindings.json", Base), "[]"),
		(format!("{}/User/tasks.json", Base), "{}"),
		(format!("{}/User/extensions.json", Base), "[]"),
		(format!("{}/User/mcp.json", Base), "{}"),
	];

	for (FilePath, DefaultContent) in &DefaultFiles {
		if !std::path::Path::new(FilePath).exists() {
			match std::fs::write(FilePath, DefaultContent) {
				Err(E) => {
					dev_log!(
						"lifecycle",
						"Failed to create default file {}: {}",
						FilePath,
						E
					);
				},

				Ok(_) => {},
			}
		}
	}

	dev_log!("lifecycle", "userdata dirs initialized at: {}/User/", Base);
}

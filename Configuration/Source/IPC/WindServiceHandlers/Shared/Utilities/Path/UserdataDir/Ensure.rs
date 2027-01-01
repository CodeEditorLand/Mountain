//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Ensure: scaffold
//!
//! ## Contract
//!
//! - `Fn()`: on the first call creates the userdata directories (`User`,
//!   `User/globalStorage`, `User/profiles/__default__profile__`,
//!   `User/snippets`, `User/prompts`, `User/cacheHome`, `logs`,
//!   `User/workspaceStorage`, `CachedConfigurations/defaults/
//!   __default__profile__-configurationDefaultsOverrides`) and writes the
//!   default files (`settings.json` `{}`, `keybindings.json` `[]`, `tasks.json`
//!   `{}`, `extensions.json` `[]`, `mcp.json` `{}`).
//! - `MUST` run the scaffolding at most once per process (mechanism:
//!   `AtomicBool::swap`).
//! - `MUST NOT` overwrite an existing default file (mechanism: `Path::exists`
//!   guard).
//!
//! ## Limits
//!
//! - Logs per-directory and per-file failures and continues; it returns no
//!   error and does not retry.
//! - The flag is set before the work, so a partial failure is not retried.

/// Creates the userdata directories and default files on first call.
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

	let Port = Hosted::File::Port::Local::PortLocal::New();

	for Directory in &Dirs {
		if let Err(E) =
			Port.Create_Directory(std::path::Path::new(Directory), true)

		{
			dev_log!(
				"lifecycle",

				"Failed to create userdata dir {}: {}",

				Directory,

				E
			);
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
		let At = std::path::Path::new(FilePath);

		if !Port.Exists(At).unwrap_or(false) {
			if let Err(E) = Port.Write(At, DefaultContent.as_bytes()) {
				dev_log!(
					"lifecycle",

					"Failed to create default file {}: {}",

					FilePath,

					E
				);
			}
		}
	}

	dev_log!("lifecycle", "userdata dirs initialized at: {}/User/", Base);
}

use Hosted::File::Port::{Local, Provider, Provider::PortProvider as _};

use crate::dev_log;

//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::HealExecutableBits: HealExecutableBits

/// Walk an installed extension directory and chmod +x any file that
/// matches the same executable heuristic as fresh installs. Used on the
/// idempotent reinstall path so users who installed extensions before
/// the exec-bit promotion landed don't need to manually `chmod` shipped
/// binaries (`rust-analyzer/server/rust-analyzer`,
/// `openai.chatgpt/bin/<triple>/codex`, `Dart-Code/bin/dart`, etc.).
/// Errors are swallowed - this is a best-effort heal, never the reason
/// an install fails. A file we can't open or stat just keeps its
/// existing mode and the extension's `spawn` will surface the same
/// EACCES it would have anyway.
#[cfg(unix)]
pub fn Fn(InstalledAt:&Path) {

	fn IsBinSegment(Segment:&std::ffi::OsStr) -> bool {
		matches!(
			M!(Let_Some(Segment.to_str(), Name, {
				return false;
			})),

			"bin" | "server" | "tools" | "omnisharp" | "adapter" | "native"
		)
	}

	fn LooksExecutable(Target:&Path, RelativeFromRoot:&Path) -> bool {
		if RelativeFromRoot
			.components()
			.any(|Component| IsBinSegment(Component.as_os_str()))

		{
			return true;
		}

		let Ok(mut Handle) = std::fs::File::open(Target) else {
			return false;
		};

		let mut Probe = [0u8; 4];

		let Ok(BytesRead) = Handle.read(&mut Probe) else {
			return false;
		};

		if BytesRead < 2 {
			return false;
		}

		(&Probe[..2] == b"#!")

			|| (BytesRead >= 4 && &Probe[..4] == b"\x7FELF")

			|| (BytesRead >= 4
				&& matches!(
					&Probe[..4],

					b"\xCF\xFA\xED\xFE"
						| b"\xCE\xFA\xED\xFE"
						| b"\xFE\xED\xFA\xCF"
						| b"\xFE\xED\xFA\xCE"
						| b"\xCA\xFE\xBA\xBE"
						| b"\xBE\xBA\xFE\xCA"
				))
	}

	fn Walk(Directory:&Path, Root:&Path, Healed:&mut usize) {
		let Ok(Entries) = std::fs::read_dir(Directory) else {
			return;
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			let Ok(Metadata) = Entry.metadata() else {
				continue;
			};

			if Metadata.is_dir() {
				// Skip the bundled-deps tree by name - chmod-ing every
				// file under node_modules is wasteful and chmod-ing
				// `.bin` shims is what the npm install lifecycle
				// already handles. If an extension genuinely needs a
				// binary inside node_modules executable, its postinstall
				// will mark it.
				if Entry.file_name() == "node_modules" {
					continue;
				}

				Walk(&Path, Root, Healed);

				continue;
			}

			let Ok(Relative) = Path.strip_prefix(Root) else {
				continue;
			};

			let Mode = Metadata.permissions().mode() & 0o777;

			if Mode & 0o100 != 0 {
				// Owner-exec already set; trust it.
				continue;
			}

			if !LooksExecutable(&Path, Relative) {
				continue;
			}

			if std::fs::set_permissions(
				&Path,

				std::fs::Permissions::from_mode((Mode | 0o755) & 0o755),
			)
			.is_ok()

			{
				*Healed += 1;
			}
		}
	}

	let mut Healed:usize = 0;

	Walk(InstalledAt, InstalledAt, &mut Healed);

	use std::{io::Read, os::unix::fs::PermissionsExt};

	if Healed > 0 {
		dev_log!(
			"extensions",

			"[VSIXInstaller] Healed {} executable bit(s) under {}",

			Healed,

			InstalledAt.display()
		);
	}
}

use std::{
	fs::{self, File},
	io::{self, Read},
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;

use sha2::{Digest as _, Sha256};

use zip::ZipArchive;

use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

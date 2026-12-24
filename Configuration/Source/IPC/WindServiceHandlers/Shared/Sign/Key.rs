//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::Key: profile signing key
//!

use std::sync::OnceLock;

use crate::dev_log;

/// Reads or creates the profile signing key.
pub fn Fn() -> &'static Vec<u8> {
	static SigningKey:OnceLock<Vec<u8>> = OnceLock::new();

	SigningKey.get_or_init(|| {
		let Directory = dirs::data_dir().map(|Data| Data.join("Land"));

		if let Some(Directory) = Directory {
			let Path = Directory.join("signing.key");

			if let Ok(Bytes) = std::fs::read(&Path) {
				if Bytes.len() == 32 {
					return Bytes;
				}
			}

			let Generated:[u8; 32] = rand::random();

			if std::fs::create_dir_all(&Directory).is_ok()
				&& std::fs::write(&Path, Generated).is_ok()
			{
				return Generated.to_vec();
			}

			dev_log!(
				"ipc",
				"warn: [Sign] could not persist signing key at {}; using an \
				 ephemeral key",
				Path.display()
			);

			return Generated.to_vec();
		}

		rand::random::<[u8; 32]>().to_vec()
	})
}

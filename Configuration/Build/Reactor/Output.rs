//! # Build::Reactor::Output: atomic write-if-changed for reactor outputs

/// Write `Bytes` to `Path` only when they differ, replacing the file
/// atomically through a sibling temporary file. Answers whether the file
/// changed.
pub(super) fn Write_If_Changed(
	Path: &Path,

	Bytes: &[u8],
) -> std::io::Result<bool> {
	if let Ok(Existing) = std::fs::read(Path) {
		if Existing == Bytes {
			return Ok(false);
		}
	}

	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent)?;
	}

	let Name = Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("out");

	let Temp = Path.with_file_name(format!(
		".{Name}.land-build-tmp-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, Ordering::Relaxed)
	));

	std::fs::write(&Temp, Bytes)?;

	match std::fs::rename(&Temp, Path) {
		Ok(()) => Ok(true),

		Err(Why) => {
			let _ = std::fs::remove_file(&Temp);

			Err(Why)
		},
	}
}

/// Distinguishes sibling temporary files written by one build-script process.
static NEXT: AtomicU64 = AtomicU64::new(0);

use std::{
	path::Path,
	sync::atomic::{AtomicU64, Ordering},
};

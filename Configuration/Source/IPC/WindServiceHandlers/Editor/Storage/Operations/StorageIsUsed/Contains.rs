//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageIsUsed::Contains: directory containment check
//!

/// Whether `Requested` is `Directory` or lies below it.
pub(super) fn Fn(Requested:&str, Directory:&str) -> bool {
	let Trimmed = Directory.trim_end_matches('/');

	!Trimmed.is_empty()
		&& (Requested == Trimmed
			|| Requested.starts_with(&format!("{Trimmed}/")))
}

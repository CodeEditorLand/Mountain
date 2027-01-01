//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Size::Directory_Size: recursive extension directory size

/// Recursive byte size of an extension directory, skipping symlinks. A missing
/// or unreadable path reports `0`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled) fn Fn(
	Path: &std::path::Path,
) -> u64 {
	let Ok(Metadata) = std::fs::metadata(Path) else {
		return 0;
	};

	if Metadata.is_file() {
		return Metadata.len();
	}

	let mut Total = 0u64;

	let mut Stack = vec![Path.to_path_buf()];

	while let Some(Directory) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Directory) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Ok(Kind) = Entry.file_type() else {
				continue;
			};

			if Kind.is_symlink() {
				continue;
			}

			if Kind.is_dir() {
				Stack.push(Entry.path());
			} else if Kind.is_file() {
				if let Ok(Meta) = Entry.metadata() {
					Total = Total.saturating_add(Meta.len());
				}
			}
		}
	}

	Total
}

//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::Dispatch::ShouldTruncate: open-for-write truncation decision
//!
//! ## Contract
//!
//! - `Fn(Create, Append, Truncate) -> bool`: true when the explicit `truncate`
//!   flag is set, or when the descriptor is opened with `create:true` and
//!   `append:false`.
//!
//! ## Why
//!
//! VS Code's buffered save (`FileService.doWriteBuffered`) opens a resource
//! with `{ create: true, unlock, append }` and then writes the new bytes at
//! position 0; it never sends `truncate: true`. Opening with `create` alone
//! kept stale trailing bytes when the new content was shorter than the old
//! file. `create && !append` has the same replace semantics as Node's `'w'`
//! flag, while `append:true` keeps existing content.
//!
//! ## Limits
//!
//! - The decision only applies inside the `create` branch of `FileOpenFd`;
//!   read-only opens (`create:false`) never truncate.

/// Whether an open-for-write descriptor must truncate the existing file.
pub(crate) fn Fn(Create: bool, Append: bool, Truncate: bool) -> bool {
	Truncate || (Create && !Append)
}

#[cfg(test)]
mod Test {
	use super::Fn;

	#[test]
	fn Explicit_Truncate_Wins() {
		assert!(Fn(true, false, true));

		assert!(Fn(true, true, true));
	}

	#[test]
	fn Create_Without_Append_Truncates_For_Buffered_Saves() {
		assert!(Fn(true, false, false));
	}

	#[test]
	fn Append_Keeps_Existing_Content() {
		assert!(!Fn(true, true, false));
	}

	#[test]
	fn Non_Create_Never_Truncates() {
		assert!(!Fn(false, false, false));

		assert!(!Fn(false, true, false));
	}
}

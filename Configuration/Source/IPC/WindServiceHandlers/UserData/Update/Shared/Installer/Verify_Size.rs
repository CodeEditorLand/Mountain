//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Installer::Verify_Size: release asset size rule

/// Whether a downloaded installer's byte length matches the release asset's
/// declared `size`.
///
/// A declared size of `0` means the feed omitted the size; any non-empty
/// download is then accepted here and left to the optional `.sha256` sidecar
/// check in `Verify_Installer`.
pub fn Fn(Actual: u64, Declared: u64) -> bool {
	Declared == 0 || Actual == Declared
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Declared_Size_Zero_Accepts_Any_Length() {
		assert!(super::Fn(0, 0));

		assert!(super::Fn(1234, 0));
	}

	#[test]
	fn Declared_Size_Requires_Exact_Length() {
		assert!(super::Fn(1234, 1234));

		assert!(!super::Fn(1233, 1234));

		assert!(!super::Fn(1235, 1234));
	}
}

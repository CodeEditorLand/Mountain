//! # TrackTest::Protocol::Wire::DerivesTheFileTypeContract: Asserts the four file-type values, or skips when the pinned Editor is absent.

/// Asserts the four file-type values, or skips when the pinned Editor is
/// absent.
#[test]
fn Fn() {

	let Editor = Root().join("../../../Dependency/Microsoft/Dependency/Editor");

	if !Editor.join(crate::Protocol::Source::FileType::Source::Const).exists() {
		return;
	}

	let Rows = M!(Take_Ok(
		crate::Protocol::Source::FileType::Fn::Fn(&Editor),

		Each,

		Each,

		{ panic!("the declaration must be readable:\n{}", Each.join("\n")) }
	));

	let Find = |Name:&str| {
		Rows.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} must be declared"))
			.Value
	};

	assert_eq!(Find("Unknown"), 0);

	assert_eq!(Find("File"), 1);

	assert_eq!(Find("Directory"), 2);

	assert_eq!(Find("SymbolicLink"), 64);

	// Read by declaration, so the unrelated `File = 0` and `File = 16`
	// elsewhere in the same file are not picked up.
	assert_eq!(Rows.len(), 4);
}

use crate::TrackTest::Support::Model::Root::Fn as Root;

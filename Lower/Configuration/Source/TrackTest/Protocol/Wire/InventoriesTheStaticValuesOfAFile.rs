//! # TrackTest::Protocol::Wire::InventoriesTheStaticValuesOfAFile: Asserts the literal inventory finds 37 registration wires and every row has an owner and line.

/// Asserts the literal inventory finds 37 registration wires and every row has
/// an owner and line.
#[test]
fn Fn() {

	let Rows = match crate::Protocol::Source::Literal::Fn::Fn(
		&Root(),

		crate::Protocol::Wire::Codec::Domain::Const,
	) {
		Ok(Each) => Each,

		Err(Each) => panic!("the file must be readable:\n{}", Each.join("\n")),
	};

	// The registration table's wire names are literals with an external
	// contract; the inventory finds them, with the declaration that owns them.

	assert_eq!(
		Rows.iter()
			.filter(|Each| {
				Each.Value.starts_with("register_")

					&& Each.Value.ends_with("_provider")
			})
			.count(),

		37
	);

	assert!(
		Rows.iter().any(|Each| Each.Kind == "Str" && Each.Value == "options")
	);

	assert!(Rows.iter().all(|Each| !Each.Owner.is_empty() && Each.Line > 0));
}

use crate::TrackTest::Support::Model::Root::Fn as Root;

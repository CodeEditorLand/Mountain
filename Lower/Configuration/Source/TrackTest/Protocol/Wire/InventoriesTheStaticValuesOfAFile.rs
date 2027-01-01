//! # TrackTest::Protocol::Wire::InventoriesTheStaticValuesOfAFile: literal inventory invariants
//!
//! ## Contract
//!
//! - The literal inventory finds every registration wire the derived provider
//!   table declares (the inventory count equals `Model.Provider.len()`), with
//!   the declaration that owns each row.
//! - Every inventory row has a non-empty owner and a positive source line; a
//!   row without provenance is refused.
//! - The inventory reads string literals (`Kind == "Str"`), including the
//!   handler's own `options` key.
//!
//! ## Limits
//!
//! - The exact registration count is owned by the derivation; the invariant
//!   ties the inventory to the derived table instead of pinning a number.

/// Asserts the literal inventory agrees with the derived provider table and
/// every row carries provenance.
#[test]
fn Fn() {
	let Rows = match crate::Protocol::Source::Literal::Fn::Fn(
		&Root(),
		crate::Protocol::Wire::Codec::Domain::Const,
	) {
		Ok(Each) => Each,

		Err(Each) => panic!("the file must be readable:\n{}", Each.join("\n")),
	};

	assert!(!Rows.is_empty());

	let Registrations = Rows
		.iter()
		.filter(|Each| {
			Each.Value.starts_with("register_")
				&& Each.Value.ends_with("_provider")
		})
		.count();

	assert_eq!(
		Registrations,
		Model().Provider.len(),
		"the literal inventory must find every derived registration wire"
	);

	assert!(
		Rows.iter().any(|Each| Each.Kind == "Str" && Each.Value == "options")
	);

	assert!(Rows.iter().all(|Each| !Each.Owner.is_empty() && Each.Line > 0));
}

use crate::TrackTest::Support::Model::{Model::Fn as Model, Root::Fn as Root};

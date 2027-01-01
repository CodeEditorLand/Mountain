//! # TrackTest::Declaration::ReadsATableInSourceOrder: Asserts table rows keep their source order.

/// Asserts table rows keep their source order.
#[test]
fn Fn() {

	let File = syn::parse_file(
		"pub const Const:&[(&str, ProviderType::DTOProviderType)] = &[(\"b\", \
		 ProviderType::DTOProviderType::Rename), (\"a\", ProviderType::DTOProviderType::Hover)];",
	)
	.expect("the fixture must parse");

	let Rows:Vec<Provider::ModelProvider> = M!(Take_Ok(
		Table::Fn::Fn(&File),

		Each,

		Each,

		panic!("the table must read: {Each}")
	));

	assert_eq!(Rows[0].Wire, "b");

	assert_eq!(Rows[1].Provider, "Hover");
}

use crate::Track::{Declaration::Table, Model::Provider};

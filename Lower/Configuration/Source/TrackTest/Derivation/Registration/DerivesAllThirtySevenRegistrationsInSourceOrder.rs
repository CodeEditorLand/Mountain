//! # TrackTest::Derivation::Registration::DerivesAllThirtySevenRegistrationsInSourceOrder: Asserts 37 provider rows in source order, first Hover, last DocumentDropEdit.

/// Asserts 37 provider rows in source order, first Hover, last
/// DocumentDropEdit, all realised by `CreateProviderEffect`.
#[test]
fn Fn() {

	let Model = Model();

	assert_eq!(Model.Provider.len(), 37);

	assert_eq!(Model.Provider[0].Wire, "register_hover_provider");

	assert_eq!(Model.Provider[0].Provider, "Hover");

	assert_eq!(Model.Provider[1].Wire, "register_completion_item_provider");

	assert_eq!(Model.Provider[1].Provider, "Completion");

	assert_eq!(Model.Provider[36].Wire, "register_document_drop_edit_provider");

	assert_eq!(Model.Provider[36].Provider, "DocumentDropEdit");

	for Each in &Model.Provider {
		assert_eq!(Each.Realization, "CreateProviderEffect");
	}
}

use crate::TrackTest::Support::Model::Model::Fn as Model;

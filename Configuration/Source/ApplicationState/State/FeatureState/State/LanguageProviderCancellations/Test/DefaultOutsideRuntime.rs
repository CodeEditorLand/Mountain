//! # LibraryMountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {
	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty snapshot and spawns nothing.
	let State = FeatureState::default();

	assert!(State.LanguageProviderCancellations.IsEmpty());

	assert_eq!(State.LanguageProviderCancellations.Len(), 0);

	assert!(State.LanguageProviderCancellations.Sender("missing").is_none());

	assert!(!State.LanguageProviderCancellations.Contains("missing"));

	let Handle = Handle::new();

	assert!(Handle.Snapshot().Cancellations.is_empty());
}

use crate::ApplicationState::State::FeatureState::State::{
	LanguageProviderCancellations::Handle::Handle,
	Struct as FeatureState,
};

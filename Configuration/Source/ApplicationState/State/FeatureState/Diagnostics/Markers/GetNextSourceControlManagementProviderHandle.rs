//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::GetNextSourceControlManagementProviderHandle: GetNextSourceControlManagementProviderHandle

#[cfg(not(feature = "ReactorDiagnostics"))]
impl MarkerState {

	/// Gets the next available unique identifier for an SCM provider.
	pub fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.NextSourceControlManagementProviderHandle
			.fetch_add(1, AtomicOrdering::Relaxed)
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl MarkerState {

	/// Gets the next available unique identifier for an SCM provider.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: the counter is owned
	/// by the markers reactor and incremented through a typed command whose
	/// reply carries the value before incrementing.
	pub async fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.Handle.NextProviderHandle().await
	}
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::Struct as MarkerState,
	},
	dev_log,
};

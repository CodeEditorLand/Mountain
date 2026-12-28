//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::SetByOwner: SetByOwner

#[cfg(not(feature = "ReactorDiagnostics"))]
impl Struct {

	/// Sets all diagnostics for a specific owner.
	pub fn SetByOwner(
		&self,

		owner:String,

		diagnostics:HashMap<String, Vec<MarkerDataDTO>>,
	) {
		let _ = self.Registrations.Replace_Diagnostic(&owner, &owner);

		let _ = self
			.DiagnosticsMap
			.insert(owner, diagnostics.into_iter().collect());

		dev_log!(
			"extensions",

			"[DiagnosticsState] Diagnostics updated for owner"
		);
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl Struct {

	/// Sets all diagnostics for a specific owner.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `SetByOwner` command's reply after the new snapshot is published.
	pub async fn SetByOwner(
		&self,

		owner:String,

		diagnostics:HashMap<String, Vec<MarkerDataDTO>>,
	) {
		let _ = self.Registrations.Replace_Diagnostic(&owner, &owner);

		self.DiagnosticsMap.SetByOwner(owner, diagnostics).await;

		dev_log!(
			"extensions",

			"[DiagnosticsState] Diagnostics updated for owner"
		);
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		State::FeatureState::Diagnostics::Diagnostics::Struct,
	},
	dev_log,
};

use Common::Contract::Diagnostic::DTO::MarkerData::Struct as MarkerDataDTO;

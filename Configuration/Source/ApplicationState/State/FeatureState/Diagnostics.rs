//! # Mountain::ApplicationState::State::FeatureState::Diagnostics: diagnostic markers by owner and resource
//!
//! ## Contract
//!
//! - `DiagnosticsState`: maps owner to resource URI to `Vec<MarkerDataDTO>`.
//! - `GetAll`/`GetByOwner`/`GetByOwnerAndResource`: return cloned maps or
//!   vectors; a missing owner or resource yields an empty value.
//! - `SetByOwner`/`SetByOwnerAndResource`: replace an owner's map or one
//!   resource's markers.
//! - `ClearByOwner`/`ClearByOwnerAndResource`/`ClearAll`: remove entries.
//!
//! ## Limits
//!
//! - Missing owners and resources yield empty maps or vectors rather than
//!   `None`.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{ApplicationState::DTO::MarkerDataDTO::MarkerDataDTO, dev_log};

/// Diagnostic errors state containing markers by owner and resource.
#[derive(Clone)]
pub struct DiagnosticsState {
	/// Diagnostics map organized by owner and resource URI.
	/// Structure: owner -> resource URI -> list of markers
	pub DiagnosticsMap:
		Arc<BBTreeMap<String, HashMap<String, Vec<MarkerDataDTO>>>>,
}

impl Default for DiagnosticsState {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[DiagnosticsState] Initializing default diagnostics state..."
		);

		Self { DiagnosticsMap:Arc::new(BBTreeMap::new()) }
	}
}

impl DiagnosticsState {
	/// Gets all diagnostics for all owners and resources.
	pub fn GetAll(
		&self,
	) -> HashMap<String, HashMap<String, Vec<MarkerDataDTO>>> {
		self.DiagnosticsMap.range_cloned::<String, _>(..).collect()
	}

	/// Gets all diagnostics for a specific owner.
	pub fn GetByOwner(
		&self,

		owner:&str,
	) -> HashMap<String, Vec<MarkerDataDTO>> {
		M!(self
			.DiagnosticsMap
			.read(owner, |_, Resources| Resources.clone())
			|> Default)
	}

	/// Gets all diagnostics for a specific owner and resource.
	pub fn GetByOwnerAndResource(
		&self,

		owner:&str,

		resource:&str,
	) -> Vec<MarkerDataDTO> {
		M!(self.DiagnosticsMap.read(owner, |_, Resources| Resources.get(resource).cloned()).flatten() |> Default)
	}

	/// Sets all diagnostics for a specific owner.
	pub fn SetByOwner(
		&self,

		owner:String,

		diagnostics:HashMap<String, Vec<MarkerDataDTO>>,
	) {
		let _ = self.DiagnosticsMap.insert(owner, diagnostics);

		dev_log!(
			"extensions",
			"[DiagnosticsState] Diagnostics updated for owner"
		);
	}

	/// Sets diagnostics for a specific owner and resource.
	pub fn SetByOwnerAndResource(
		&self,

		owner:String,

		resource:String,

		markers:Vec<MarkerDataDTO>,
	) {
		let _ = self.DiagnosticsMap.update_or_insert(
			owner,
			HashMap::new(),
			|_, Resources, _| {
				Resources.insert(resource, markers);
			},
		);

		dev_log!(
			"extensions",
			"[DiagnosticsState] Diagnostics updated for owner and resource"
		);
	}

	/// Clears all diagnostics for a specific owner.
	pub fn ClearByOwner(&self, owner:&str) {
		self.DiagnosticsMap.remove(owner);

		dev_log!(
			"extensions",
			"[DiagnosticsState] Diagnostics cleared for owner: {}",
			owner
		);
	}

	/// Clears diagnostics for a specific owner and resource.
	pub fn ClearByOwnerAndResource(&self, owner:&str, resource:&str) {
		let Cleared = self
			.DiagnosticsMap
			.update(owner, |_, Resources| Resources.remove(resource).is_some());

		if Cleared == Some(true) {
			dev_log!(
				"extensions",
				"[DiagnosticsState] Diagnostics cleared for owner and resource"
			);
		}
	}

	/// Clears all diagnostics.
	pub fn ClearAll(&self) {
		let mut Owners = Vec::new();

		let _ = self.DiagnosticsMap.scan::<String, ()>(.., |Owner, _| {
			Owners.push(Owner.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Owner in Owners {
			self.DiagnosticsMap.remove(&Owner);
		}

		dev_log!("extensions", "[DiagnosticsState] All diagnostics cleared");
	}
}

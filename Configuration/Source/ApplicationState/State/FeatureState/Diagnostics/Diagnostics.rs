//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics: diagnostic markers by owner and resource
//!
//! ## Contract
//!
//! - `DiagnosticsDiagnostics`: maps owner to resource URI to
//!   `Vec<MarkerDataDTO>`.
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

/// Diagnostic errors state containing markers by owner and resource.
#[derive(Clone)]
pub struct DiagnosticsDiagnostics {
	/// Diagnostics map organized by owner and resource URI.
	/// Structure: owner -> resource URI -> list of markers
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub DiagnosticsMap: Arc<
		BBTreeMap<
			String,
			bbtree::unsync::BBTreeMap<String, Vec<MarkerDataDTO>>,
		>,
	>,

	/// Diagnostics map organized by owner and resource URI.
	///
	/// `ReactorDiagnostics` mode: handle to the typed diagnostics reactor,
	/// which owns the map after start and publishes immutable snapshots.
	#[cfg(feature = "ReactorDiagnostics")]
	pub DiagnosticsMap: Reactor::Handle::Handle,

	/// Typed provider-registration broker: one owner per diagnostics owner id.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod ImplDefault;

pub mod GetAll;

pub mod GetByOwner;

pub mod GetByOwnerAndResource;

pub mod SetByOwner;

pub mod SetByOwnerAndResource;

pub mod ClearByOwner;

pub mod ClearByOwnerAndResource;

pub mod ClearAll;

/// Typed diagnostics reactor (only compiled under `ReactorDiagnostics`).
#[cfg(feature = "ReactorDiagnostics")]
pub mod Reactor;

use std::sync::Arc;

use bbtree::BBTreeMap;
use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use crate::dev_log;

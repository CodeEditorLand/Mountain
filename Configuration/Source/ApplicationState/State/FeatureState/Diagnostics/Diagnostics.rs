//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics: diagnostic markers by owner and resource
//!
//! ## Contract
//!
//! - `Struct`: maps owner to resource URI to `Vec<MarkerDataDTO>`.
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

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
use crate::dev_log;

/// Diagnostic errors state containing markers by owner and resource.
#[derive(Clone)]
pub struct Struct {
	/// Diagnostics map organized by owner and resource URI.
	/// Structure: owner -> resource URI -> list of markers
	pub DiagnosticsMap:
		Arc<BBTreeMap<String, HashMap<String, Vec<MarkerDataDTO>>>>,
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

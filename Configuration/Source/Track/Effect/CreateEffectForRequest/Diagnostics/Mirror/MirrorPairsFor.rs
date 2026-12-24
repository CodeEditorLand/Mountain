//! # CreateEffectForRequest::Diagnostics::Mirror::MirrorPairsFor: mirror pair builder
//!
//! ## Contract
//!
//! - `Fn(&[String], &HashMap<String, HashMap<String, Vec<MarkerDataDTO>>>) ->
//!   Vec<Value>`: builds `[[uriComponents, markers], ...]` for `URIs` from
//!   every owner's post-update state, omitting markers whose origin is the
//!   reporting ext host.
//!
//! ## Limits
//!
//! - Sorts owner keys for deterministic wire output; does not deduplicate
//!   markers across owners.

/// Builds `[[uriComponents, markers], ...]` for `URIs` from every owner's
/// post-update state, omitting markers whose origin is the reporting ext host.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Editor::Diagnostics) fn Fn(
	URIs:&[String],

	AllOwners:&HashMap<String, HashMap<String, Vec<MarkerDataDTO>>>,
) -> Vec<Value> {
	let mut Owners:Vec<&String> = AllOwners.keys().collect();

	Owners.sort();

	URIs.iter()
		.map(|URIKey| {
			let mut Markers:Vec<MarkerDataDTO> = Vec::new();

			for Owner in &Owners {
				let Some(OwnerMarkers) = AllOwners
					.get(*Owner)
					.and_then(|Resources| Resources.get(URIKey))
				else {
					continue;
				};

				Markers.extend(
					OwnerMarkers
						.iter()
						.filter(|Marker| {
							Marker.Origin.as_deref() != Some(ExtHostOrigin::Const)
						})
						.cloned(),
				);
			}

			json!([UriComponentsOf::Fn(URIKey), Markers])
		})
		.collect()
}

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
use super::super::Origin::ExtHostOrigin;
use super::super::URI::UriComponentsOf;

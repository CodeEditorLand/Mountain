//! # CreateEffectForRequest::Diagnostics::Mirror::MirrorPairsFor: mirror pair builder
//!
//! ## Contract
//!
//! - `Fn(&[String], &BBTreeMap<String, BBTreeMap<String, Vec<MarkerDataDTO>>>) ->
//!   Vec<Value>`: builds `[[uriComponents, markers], ...]` for `URIs` from
//!   every owner's post-update state, omitting markers whose origin is the
//!   reporting ext host.
//!
//! ## Limits
//!
//! - Iterates owner keys in BBTreeMap ascending order for deterministic wire
//!   output; does not deduplicate markers across owners.

/// Builds `[[uriComponents, markers], ...]` for `URIs` from every owner's
/// post-update state, omitting markers whose origin is the reporting ext host.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Editor::Diagnostics) fn Fn(
	URIs:&[String],

	AllOwners:&BBTreeMap<String, BBTreeMap<String, Vec<MarkerDataDTO>>>,
) -> Vec<Value> {

	URIs.iter()
		.map(|URIKey| {
			let mut Markers:Vec<MarkerDataDTO> = Vec::new();

			for Resources in AllOwners.values() {
				let Some(OwnerMarkers) = Resources.get(URIKey) else {
					continue;
				};

				Markers.extend(
					OwnerMarkers
						.iter()
						.filter(|Marker| {
							Marker.Origin.as_deref()

								!= Some(ExtHostOrigin::Const)
						})
						.cloned(),
				);
			}

			json!([URIComponentsOf::Fn(URIKey), Markers])
		})
		.collect()
}


use serde_json::{Value, json};

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use super::super::{Origin::ExtHostOrigin, URI::URIComponentsOf};

use bbtree::unsync::BBTreeMap;

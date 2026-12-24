//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::DiagnosticEntryOf: fn

use std::collections::{HashMap, HashSet};
use Common::{
	Diagnostic,
	Diagnostic::{DTO::DiagnosticCollection, Manager::Trait as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

/// Extracts `(uri, markers, isTruncated)` from one entry in either the vanilla
/// `[uri, markers, isTruncated]` shape or the `{ uri, markers }` object shape.
/// Returns `None` for a malformed entry or a non-array `markers` value.
pub(crate) fn Fn(
	Entry:&Value,
) -> Option<(Value, Option<Vec<MarkerDataDTO>>, bool)> {
	let (URIValue, MarkersValue, Truncated) = match Entry {
		Value::Array(Parts) => {
			let URI = Parts.first()?.clone();

			let Markers = Parts.get(1).cloned().unwrap_or(Value::Null);

			let Truncated =
				Parts.get(2).and_then(Value::as_bool).unwrap_or(false);

			(URI, Markers, Truncated)
		},

		Value::Object(Map) => {
			let URI = Map
				.get("uri")
				.or_else(|| Map.get("resource"))
				.or_else(|| Map.get("uriComponents"))
				.cloned()?;

			let Markers = Map
				.get("markers")
				.or_else(|| Map.get("diagnostics"))
				.cloned()
				.unwrap_or(Value::Null);

			let Truncated = Map
				.get("isTruncated")
				.or_else(|| Map.get("truncated"))
				.and_then(Value::as_bool)
				.unwrap_or(false);

			(URI, Markers, Truncated)
		},

		_ => return None,
	};

	let MarkersOption = match MarkersValue {
		Value::Null => None,

		Value::Array(Items) => {
			let mut Markers = Vec::with_capacity(Items.len());

			for Item in Items {
				match serde_json::from_value::<MarkerDataDTO>(Item.clone()) {
					Ok(Marker) => Markers.push(Marker),

					Err(Error) => {
						dev_log!(
							"extensions",
							"warn: [DiagnosticProvider] skipping malformed \
							 marker: {}",
							Error
						);
					},
				}
			}

			Some(Markers)
		},

		_ => {
			dev_log!(
				"extensions",
				"warn: [DiagnosticProvider] skipping diagnostic entry with \
				 non-array markers"
			);

			return None;
		},
	};

	Some((URIValue, MarkersOption, Truncated))
}

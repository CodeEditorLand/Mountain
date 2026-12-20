//! # Mountain::Environment::DiagnosticProvider: diagnostics provider
//!
//! ## Contract
//!
//! - `Diagnostic::Manager::Trait` for `MountainEnvironment`: `SetDiagnostics`
//!   stores per-owner, per-URI markers (empty array or `None` clears) and emits
//!   `sky://diagnostics/changed` with both `Uris` and `changedURIs`;
//!   `ClearDiagnostics` removes an owner and emits empty marker sets;
//!   `GetAllDiagnostics` aggregates all owners, optionally filtered by URI and
//!   severity (`severity`/`minSeverity` caps the level).
//! - Refuses an unparseable entries payload (mechanism: `Result` returning
//!   `InvalidArgument`); a bad URI entry is skipped with a warning while the
//!   rest of the batch is kept (mechanism: `match` `continue`); emit failures
//!   are logged.
//!
//! ## Limits
//!
//! - Does not implement code actions/quick fixes, inline messages, history,
//!   export, suppression comments, telemetry, remote diagnostics or caching.
//! - Emit failures are logged and not propagated.

use Common::{
	Diagnostic,
	Diagnostic::Manager::Trait as _,
	Error::Common as Error_Common,
	IPC::SkyEvent,
};
use async_trait::async_trait;
use serde_json::{Value, json};

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::MarkerDataDTO::MarkerDataDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

// Still pending: code actions/quick-fix integration, diagnostic inline
// messages, history/undo-redo, export, suppression comments, telemetry,
// remote diagnostics, caching. Implemented below: per-owner storage, clear,
// URI filtering and minimum-severity filtering (an object filter carrying
// `severity`, or `minSeverity`, keeps markers at or below that level).
#[async_trait]
impl Diagnostic::Manager::Trait for MountainEnvironment {
	/// Sets or updates diagnostics for multiple resources from a specific
	/// owner. Empty marker arrays or `None` clear diagnostics for that URI.
	async fn SetDiagnostics(
		&self,

		Owner:String,

		EntriesDTOValue:Value,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"extensions",
			"[DiagnosticProvider] Setting diagnostics for owner: {}",
			Owner
		);

		let DeserializedEntries:Vec<(Value, Option<Vec<MarkerDataDTO>>)> =
			serde_json::from_value(EntriesDTOValue).map_err(|Error| {
				Error_Common::Enum::InvalidArgument {
					ArgumentName:"EntriesDTOValue".to_string(),
					Reason:format!(
						"Failed to deserialize diagnostic entries: {}",
						Error
					),
				}
			})?;

		let DiagnosticsMap =
			&self.ApplicationState.Feature.Diagnostics.DiagnosticsMap;

		let mut ChangedURIKeys = Vec::new();

		// `ChangedEntries` carries the post-update marker set per URI so the
		// Sky-side `cel:diagnostics:changed` listener can call
		// `IMarkerService.changeOne(owner, uri, markers)` without an extra
		// IPC round-trip per change. URIs whose markers were cleared still
		// appear here with an empty array, so the workbench replaces the
		// previous owner-set rather than leaving stale red squiggles.
		let mut ChangedEntries:Vec<serde_json::Value> = Vec::new();

		for (URIComponentsValue, MarkersOption) in DeserializedEntries {
			// Per-entry tolerance: a single malformed URI (extension
			// passed an empty `.path`, exotic scheme, or non-string
			// authority) used to fail the entire batch via `?`-prop -
			// dropping every well-formed diagnostic in the same call
			// because of one bad sibling. Mirror VS Code's
			// `MarkerService._toMarker` which returns `undefined` for
			// bad entries instead of throwing: skip the offender, log
			// once, keep going so the rest of the batch reaches the
			// renderer.
			let URIKey = match Utility::URIParsing::Fn(&URIComponentsValue) {
				Ok(URL) => URL.to_string(),

				Err(Error) => {
					dev_log!(
						"extensions",
						"warn: [DiagnosticProvider] skipping diagnostic entry \
						 with bad URI: {} (raw={:?})",
						Error,
						URIComponentsValue
					);

					continue;
				},
			};

			match URIKey.is_empty() {
				true => {
					dev_log!(
						"extensions",
						"warn: [DiagnosticProvider] skipping diagnostic entry \
						 with empty URI string"
					);

					continue;
				},

				false => {},
			}

			ChangedURIKeys.push(URIKey.clone());

			let MarkersForEvent = match MarkersOption {
				Some(Markers) => {
					if Markers.is_empty() {
						let _ = DiagnosticsMap.update(&Owner, |_, OwnerMap| {
							OwnerMap.remove(&URIKey);
						});

						Vec::new()
					} else {
						let MarkersClone = Markers.clone();

						let _ = DiagnosticsMap.update_or_insert(
							Owner.clone(),
							std::collections::HashMap::new(),
							|_, OwnerMap, _| {
								OwnerMap.insert(URIKey.clone(), Markers);
							},
						);

						MarkersClone
					}
				},

				None => {
					let _ = DiagnosticsMap.update(&Owner, |_, OwnerMap| {
						OwnerMap.remove(&URIKey);
					});

					Vec::new()
				},
			};

			ChangedEntries.push(json!({
				"markers": MarkersForEvent,
				"uri": URIKey,
			}));
		}

		// Notify the frontend that diagnostics have changed. Both keys are
		// included for backward compatibility - older listeners read `Uris`
		// (string-array) while the new SkyBridge marker bridge reads
		// `changedURIs` (per-URI marker payload) to push directly into
		// the workbench's `IMarkerService`.
		let EventPayload = json!({
			"Owner": Owner,
			"Uris": ChangedURIKeys,
			"changedURIs": ChangedEntries,
			"owner": Owner,
		});

		// Route through `LogSkyEmit` so the channel + payload size lands
		// in the `[DEV:SKY-EMIT]` histogram alongside SCM / tree-view /
		// terminal emits. Diagnostic emit volume is one of the easiest
		// signals to over- or under-count when triaging "Problems panel
		// shows count but no items"; without LogSkyEmit the channel was
		// invisible.
		match LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::DiagnosticsChanged.AsStr(),
			EventPayload,
		) {
			Err(Error) => {
				dev_log!(
					"extensions",
					"error: [DiagnosticProvider] Failed to emit \
					 'diagnostics_changed': {}",
					Error
				);
			},

			Ok(_) => {},
		}

		dev_log!(
			"extensions",
			"[DiagnosticProvider] Emitted diagnostics changed for {} URI(s)",
			ChangedURIKeys.len()
		);

		Ok(())
	}

	/// Clears all diagnostics from a specific owner.
	async fn ClearDiagnostics(
		&self,

		Owner:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"extensions",
			"[DiagnosticProvider] Clearing all diagnostics for owner: {}",
			Owner
		);

		let (ClearedCount, ChangedURIKeys):(usize, Vec<String>) = self
			.ApplicationState
			.Feature
			.Diagnostics
			.DiagnosticsMap
			.remove(&Owner)
			.map(|OwnerMap| {
				let keys:Vec<String> = OwnerMap.keys().cloned().collect();

				(keys.len(), keys)
			})
			.unwrap_or((0, vec![]));

		if !ChangedURIKeys.is_empty() {
			dev_log!(
				"extensions",
				"[DiagnosticProvider] Cleared {} diagnostics across {} URI(s)",
				ClearedCount,
				ChangedURIKeys.len()
			);

			// Clear path - every URI's marker set goes to empty so the
			// SkyBridge listener can wipe them via
			// `IMarkerService.changeOne(owner, uri, [])`.
			let ChangedEntries:Vec<serde_json::Value> = ChangedURIKeys
				.iter()
				.map(|URI| json!({ "markers": [], "uri": URI }))
				.collect();

			let EventPayload = json!({
				"Owner": Owner,
				"Uris": ChangedURIKeys,
				"changedURIs": ChangedEntries,
				"owner": Owner,
			});

			match LogSkyEmit(
				&self.ApplicationHandle,
				SkyEvent::Enum::DiagnosticsChanged.AsStr(),
				EventPayload,
			) {
				Err(Error) => {
					dev_log!(
						"extensions",
						"error: [DiagnosticProvider] Failed to emit \
						 'diagnostics_changed' on clear: {}",
						Error
					);
				},

				Ok(_) => {},
			}
		}

		Ok(())
	}

	/// Retrieves all diagnostics, optionally filtered by a resource URI.
	/// Returns diagnostics aggregated from all owners for the specified
	/// resource(s). An object filter may also carry `severity` or
	/// `minSeverity`.
	async fn GetAllDiagnostics(
		&self,

		ResourceURIFilterOption:Option<Value>,
	) -> Result<Value, Error_Common::Enum> {
		dev_log!(
			"extensions",
			"[DiagnosticProvider] Getting all diagnostics with filter: {:?}",
			ResourceURIFilterOption
		);

		// Clone only the data needed for aggregation, then release the lock
		// immediately so concurrent SetDiagnostics/ClearDiagnostics calls
		// are not blocked during the (potentially large) serialize step.
		//
		// The filter is either a URI (the historic form) or an object
		// `{ uri?, severity?, minSeverity? }`: a severity threshold keeps
		// only markers whose level is at or below it (8 Error, 4 Warning,
		// 2 Info, 1 Hint).
		let SeverityCap:Option<u32> = ResourceURIFilterOption
			.as_ref()
			.and_then(|V| V.as_object())
			.and_then(|Map| {
				Map.get("severity")
					.or_else(|| Map.get("minSeverity"))
					.and_then(Value::as_u64)
					.map(|Level| Level.min(8) as u32)
			});

		let URIInput:Option<Value> = match ResourceURIFilterOption.as_ref() {
			Some(Value::Object(Map)) => Map.get("uri").cloned(),

			Other => Other.cloned(),
		};

		let FilterURIKey = URIInput
			.as_ref()
			.map(|V| Utility::URIParsing::Fn(V).map(|U| U.to_string()))
			.transpose()?;

		let Snapshot:Vec<
			std::collections::HashMap<String, Vec<MarkerDataDTO>>,
		> = self
			.ApplicationState
			.Feature
			.Diagnostics
			.DiagnosticsMap
			.range_cloned::<String, _>(..)
			.map(|(_, OwnerMap)| OwnerMap)
			.collect();

		let mut ResultMap:std::collections::HashMap<
			String,
			Vec<MarkerDataDTO>,
		> = std::collections::HashMap::new();

		let Keep = |Markers:&Vec<MarkerDataDTO>| -> Vec<MarkerDataDTO> {
			match SeverityCap {
				Some(Cap) => {
					Markers
						.iter()
						.filter(|Each| Each.Severity <= Cap)
						.cloned()
						.collect()
				},

				None => Markers.clone(),
			}
		};

		match FilterURIKey {
			Some(FilterKey) => {
				for OwnerMap in &Snapshot {
					match OwnerMap.get(&FilterKey) {
						Some(Markers) => {
							ResultMap
								.entry(FilterKey.clone())
								.or_default()
								.extend(Keep(Markers));
						},

						None => {},
					}
				}
			},

			None => {
				for OwnerMap in &Snapshot {
					for (URIKey, Markers) in OwnerMap.iter() {
						let Kept = Keep(Markers);

						if Kept.is_empty() {
							continue;
						}

						ResultMap
							.entry(URIKey.clone())
							.or_default()
							.extend(Kept);
					}
				}
			},
		}

		let ResultList:Vec<(String, Vec<MarkerDataDTO>)> =
			ResultMap.into_iter().collect();

		dev_log!(
			"extensions",
			"[DiagnosticProvider] Returning {} diagnostic collection(s)",
			ResultList.len()
		);

		serde_json::to_value(ResultList)
			.map_err(|Error| Error_Common::Enum::from(Error))
	}
}

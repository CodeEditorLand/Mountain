//! # LibraryMountain::Environment::Runtime::DiagnosticProvider: diagnostics provider
//!
//! ## Contract
//!
//! - `Diagnostic::Manager::Trait` for `MountainEnvironment`: owns the durable
//!   per-owner URI->markers state (`ApplicationState.Feature.Diagnostics`).
//!   `SetDiagnostics` transitions `OwnerMarkersSet`/`MarkersChanged`: it
//!   replaces one URI's markers (empty array or `None` clears) and emits
//!   `sky://diagnostics/changed` with both `URIs` and `changedURIs`; each
//!   changed URI appears once with its post-update full marker DTOs (empty
//!   markers for a cleared URI), a `truncated` flag and a `truncatedURIs` list
//!   for `isTruncated` entries. `ClearDiagnostics` transitions
//!   `MarkersCleared`: it removes the owner and emits empty marker arrays for
//!   every URI the owner previously held. `GetAllDiagnostics` aggregates all
//!   owners, optionally filtered by URI and severity (`severity`/`minSeverity`
//!   caps the level).
//! - Accepts both the vanilla `$changeMany` entry shape `[uri, markers,
//!   isTruncated]` and Mountain's `[uri, markers]` / `{ uri, markers }` forms,
//!   so the ext host's `MainThreadDiagnostics.$changeMany` payload reaches the
//!   state unchanged.
//! - Preserves full `MarkerDataDTO` fields (severity, 1-based range, message,
//!   source, code, tags, relatedInformation) through storage and the
//!   `sky://diagnostics/changed` fan-out.
//! - `CreateDiagnosticCollection` mints a handle from
//!   `MainThread.Services.NextDiagnosticCollectionID`, stores `{handle, name}`
//!   in `MainThread.Services.DiagnosticCollections`;
//!   `DisposeDiagnosticCollection` removes the entry and clears that owner's
//!   diagnostics; `GetDiagnosticCollection` and `GetDiagnosticCollections`
//!   report `EntryCount` from `Feature.Diagnostics.GetByOwner(name).len()`;
//!   `OnDidChangeDiagnostics` subscribes through `SubscriptionProvider` on
//!   `languages.onDidChangeDiagnostics`.
//! - Refuses a non-array entries payload (mechanism: `Result` returning
//!   `InvalidArgument`); a bad URI or malformed marker entry is skipped with a
//!   warning while the rest of the batch is kept (mechanism: `match`
//!   `continue`); emit failures are logged.
//!
//! ## Limits
//!
//! - Does not store or compute code actions/quick fixes here: diagnostic
//!   markers keep their `code`/`source` for matching, and quick fixes are
//!   served by the LanguageFeatures code-action provider route
//!   (`language:provideCodeActions`, `MountainProvideCodeActions`, Track
//!   `provideCodeActions` -> `Registry::ProvideCodeActions`). Inline messages,
//!   history, export, suppression comments, telemetry, remote diagnostics and
//!   caching are not implemented.
//! - Emit failures are logged and not propagated.
//! - Propagates `isTruncated` from vanilla `$changeMany` (or a `truncated`
//!   object field): each `sky://diagnostics/changed` `changedURIs` entry
//!   carries `truncated: bool` and the payload carries `truncatedURIs`; the
//!   provider does not itself truncate or re-scan markers.
//! - Diagnostic collections are in-memory only; an unknown handle reads as
//!   `Ok(None)` and disposing an unknown handle is an idempotent `Ok(())`.
//! - `EntryCount` counts resource entries for the collection owner, not the
//!   total number of markers.
//! - `OnDidChangeDiagnostics` records its listener handle in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; diagnostic changes fan out through `sky://diagnostics/changed`.

// Quick fixes/code actions are not part of diagnostics storage: they are
// served by the LanguageFeatures code-action provider route
// (`language:provideCodeActions`, `MountainProvideCodeActions`). Still
// pending: diagnostic inline messages, history/undo-redo, export, suppression
// comments, telemetry, remote diagnostics, caching. Implemented below:
// per-owner storage, clear, URI filtering and minimum-severity filtering (an
// object filter carrying `severity`, or `minSeverity`, keeps markers at or
// below that level).

#[async_trait]
impl Diagnostic::Manager::Trait for MountainEnvironment {
	/// Sets or updates diagnostics for multiple resources from a specific
	/// owner (`OwnerMarkersSet` / `MarkersChanged`). Empty marker arrays or
	/// `None` clear diagnostics for that URI.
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

		let Entries = EntriesDTOValue.as_array().ok_or_else(|| {
			Error_Common::Enum::InvalidArgument {
				ArgumentName:"EntriesDTOValue".to_string(),
				Reason:"Failed to deserialize diagnostic entries: expected an \
				         array of [uri, markers] entries"
					.to_string(),
			}
		})?;

		let DiagnosticsMap =
			&self.ApplicationState.Feature.Diagnostics.DiagnosticsMap;

		let mut ChangedURIKeys = Vec::new();

		let mut SeenURIs:HashSet<String> = HashSet::new();

		let mut TruncatedURIKeys:Vec<String> = Vec::new();

		// `ChangedEntries` carries the post-update marker set per URI so the
		// Sky-side `cel:diagnostics:changed` listener can call
		// `IMarkerService.changeOne(owner, uri, markers)` without an extra
		// IPC round-trip per change. URIs whose markers were cleared still
		// appear here with an empty array, so the workbench replaces the
		// previous owner-set rather than leaving stale red squiggles.
		for Entry in Entries {
			let Some((URIComponentsValue, MarkersOption, Truncated)) =
				DiagnosticEntryOf::Fn(Entry)
			else {
				dev_log!(
					"extensions",
					"warn: [DiagnosticProvider] skipping malformed diagnostic \
					 entry: {:?}",
					Entry
				);

				continue;
			};

			// Per-entry tolerance: a single malformed URI (extension
			// passed an empty `.path`, exotic scheme, or non-string
			// authority) used to fail the entire batch via `?`-prop -
			// dropping every well-formed diagnostic in the same call
			// because of one bad sibling. Mirror VS Code's
			// `MarkerService._toMarker` which returns `undefined` for
			// bad entries instead of throwing: skip the offender, log
			// once, keep going so the rest of the batch reaches the
			// renderer.
			let URIKey = match crate::VSCode::base::common::uri::URI::from::Fn(
				&URIComponentsValue,
			) {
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

			match MarkersOption {
				Some(Markers) if Markers.is_empty() => {
					#[cfg(not(feature = "ReactorDiagnostics"))]
					{
						let _ = DiagnosticsMap.update(&Owner, |_, OwnerMap| {
							OwnerMap.remove(&URIKey);
						});
					}

					#[cfg(feature = "ReactorDiagnostics")]
					{
						let _ = DiagnosticsMap
							.ClearByOwnerAndResource(&Owner, &URIKey)
							.await;
					}
				},

				Some(Markers) => {
					#[cfg(not(feature = "ReactorDiagnostics"))]
					{
						let _ = DiagnosticsMap.update_or_insert(
							Owner.clone(),
							HashMap::new(),
							|_, OwnerMap, _| {
								OwnerMap.insert(URIKey.clone(), Markers);
							},
						);
					}

					#[cfg(feature = "ReactorDiagnostics")]
					{
						let _ = DiagnosticsMap
							.SetByOwnerAndResource(
								Owner.clone(),
								URIKey.clone(),
								Markers,
							)
							.await;
					}
				},

				None => {
					#[cfg(not(feature = "ReactorDiagnostics"))]
					{
						let _ = DiagnosticsMap.update(&Owner, |_, OwnerMap| {
							OwnerMap.remove(&URIKey);
						});
					}

					#[cfg(feature = "ReactorDiagnostics")]
					{
						let _ = DiagnosticsMap
							.ClearByOwnerAndResource(&Owner, &URIKey)
							.await;
					}
				},
			}

			if SeenURIs.insert(URIKey.clone()) {
				if Truncated {
					TruncatedURIKeys.push(URIKey.clone());
				}

				ChangedURIKeys.push(URIKey);
			}
		}

		// Build the fan-out from the post-update state so every changed URI
		// carries its exact full marker DTOs (and `[]` for a cleared URI),
		// never a stale partial delta.
		let OwnerMarkers =
			self.ApplicationState.Feature.Diagnostics.GetByOwner(&Owner);

		let ChangedEntries:Vec<serde_json::Value> = ChangedURIKeys
			.iter()
			.map(|URIKey| {
				json!({
					"markers": OwnerMarkers.get(URIKey).cloned().unwrap_or_default(),
					"truncated": TruncatedURIKeys.contains(URIKey),
					"uri": URIKey,
				})
			})
			.collect();

		// Notify the frontend that diagnostics have changed. Both keys are
		// included for backward compatibility - older listeners read `URIs`
		// (string-array) while the new SkyBridge marker bridge reads
		// `changedURIs` (per-URI marker payload) to push directly into
		// the workbench's `IMarkerService`.
		let EventPayload = json!({
			"Owner": Owner,
			"Uris": ChangedURIKeys,
			"changedURIs": ChangedEntries,
			"owner": Owner,
			"truncatedURIs": TruncatedURIKeys,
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

	/// Clears all diagnostics from a specific owner (`MarkersCleared`).
	async fn ClearDiagnostics(
		&self,

		Owner:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"extensions",
			"[DiagnosticProvider] Clearing all diagnostics for owner: {}",
			Owner
		);

		#[cfg(not(feature = "ReactorDiagnostics"))]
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

		#[cfg(feature = "ReactorDiagnostics")]
		let (ClearedCount, ChangedURIKeys):(usize, Vec<String>) = self
			.ApplicationState
			.Feature
			.Diagnostics
			.DiagnosticsMap
			.ClearByOwner(&Owner)
			.await
			.map(|Keys| (Keys.len(), Keys))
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
				.map(
					|URI| json!({ "markers": [], "truncated": false, "uri": URI }),
				)
				.collect();

			let EventPayload = json!({
				"Owner": Owner,
				"Uris": ChangedURIKeys,
				"changedURIs": ChangedEntries,
				"owner": Owner,
				"truncatedURIs": [],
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
			.map(|V| {
				crate::VSCode::base::common::uri::URI::from::Fn(V)
					.map(|U| U.to_string())
			})
			.transpose()?;

		#[cfg(not(feature = "ReactorDiagnostics"))]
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

		#[cfg(feature = "ReactorDiagnostics")]
		let Snapshot:Vec<
			std::collections::HashMap<String, Vec<MarkerDataDTO>>,
		> = self.ApplicationState.Feature.Diagnostics.DiagnosticsMap.Read(
			|Owners| {
				Owners
					.iter()
					.map(|(_, Resources)| {
						Resources
							.iter()
							.map(|(URIKey, Markers)| {
								(URIKey.clone(), (**Markers).clone())
							})
							.collect()
					})
					.collect()
			},
		);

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

	/// Creates a named diagnostic collection and returns its handle.
	async fn CreateDiagnosticCollection(
		&self,

		Name:String,
	) -> Result<u32, Error_Common::Enum> {
		let Handle = crate::MainThreadNext!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.NextDiagnosticCollectionID
		) as u32;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.DiagnosticCollections,
			Insert(
				Handle.to_string(),
				json!({ "handle": Handle, "name": Name }),
			)
		);

		dev_log!(
			"extensions",
			"[DiagnosticProvider] Created diagnostic collection handle={} \
			 name='{}'",
			Handle,
			Name
		);

		Ok(Handle)
	}

	/// Disposes a diagnostic collection and clears its owner's diagnostics.
	async fn DisposeDiagnosticCollection(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		let Key = Handle.to_string();

		let Removed = crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.DiagnosticCollections,
			Remove(&Key)
		);

		if let Some(Entry) = Removed {
			if let Some(Name) = Entry.get("name").and_then(Value::as_str) {
				#[cfg(not(feature = "ReactorDiagnostics"))]
				self.ApplicationState.Feature.Diagnostics.ClearByOwner(Name);

				#[cfg(feature = "ReactorDiagnostics")]
				self.ApplicationState
					.Feature
					.Diagnostics
					.ClearByOwner(Name)
					.await;
			}
		} else {
			dev_log!(
				"extensions",
				"warn: [DiagnosticProvider] Dispose unknown diagnostic \
				 collection handle={}",
				Handle
			);
		}

		Ok(())
	}

	/// Returns one named diagnostic collection, or `None` for an unknown
	/// handle.
	async fn GetDiagnosticCollection(
		&self,

		Handle:u32,
	) -> Result<Option<DiagnosticCollection>, Error_Common::Enum> {
		let Key = Handle.to_string();

		let Some(Entry) = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.DiagnosticCollections
			.Get(&Key)
		else {
			return Ok(None);
		};

		let Name =
			Entry.get("name").and_then(Value::as_str).unwrap_or("").to_string();

		let EntryCount =
			self.ApplicationState.Feature.Diagnostics.GetByOwner(&Name).len()
				as u32;

		Ok(Some(DiagnosticCollection { EntryCount, Handle, Name }))
	}

	/// Returns every named diagnostic collection.
	async fn GetDiagnosticCollections(
		&self,
	) -> Result<Vec<DiagnosticCollection>, Error_Common::Enum> {
		let mut Collections = Vec::new();

		for Entry in self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.DiagnosticCollections
			.Values()
		{
			let Handle =
				Entry.get("handle").and_then(Value::as_u64).unwrap_or(0) as u32;

			let Name = Entry
				.get("name")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let EntryCount = self
				.ApplicationState
				.Feature
				.Diagnostics
				.GetByOwner(&Name)
				.len() as u32;

			Collections.push(DiagnosticCollection { EntryCount, Handle, Name });
		}

		Ok(Collections)
	}

	/// Subscribes `ListenerHandle` to diagnostic-change notifications.
	async fn OnDidChangeDiagnostics(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"languages.onDidChangeDiagnostics",

			ListenerHandle,
		);

		Ok(())
	}
}

/// DiagnosticEntryOf.
pub mod DiagnosticEntryOf;

use std::collections::{HashMap, HashSet};

use Common::{
	Diagnostic,
	Diagnostic::{
		DTO::DiagnosticCollection::Struct as DiagnosticCollection,
		Manager::Trait as _,
	},
	Error::Common as Error_Common,
	IPC::SkyEvent,
};
use async_trait::async_trait;
use serde_json::{Value, json};

use super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

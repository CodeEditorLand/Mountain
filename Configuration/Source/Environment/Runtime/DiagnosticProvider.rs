//! # LibraryMountain::Environment::Runtime::DiagnosticProvider: diagnostics provider
//!
//! ## Contract
//!
//! - `Diagnostic::Manager::DiagnosticManager` for `MountainEnvironment`: owns the durable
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
//! - `GetAllDiagnostics` keeps its historic return shape: a JSON array of
//!   `[uri, [MarkerDataDTO...]]` pairs in ascending URI order. The optional
//!   filter is either the legacy resource URI or an object parsed by
//!   `Filter::Spec::Parse`; alongside `uri`, `severity`/`minSeverity` it
//!   supports `owner`, `source`, `code`, `tag`/`tags`, `scheme`,
//!   `authority`/`remoteAuthority`, `workspaceFolder`/`under` scoping and
//!   `suppress`/`applySuppression` (query-time suppression via
//!   `Suppression::RulesOf`; `SetDiagnostics` storage and the changed-event
//!   fan-out still carry every marker).
//! - Query modes: a filter with `export` (`true`/`json`/`summary`/`sarif`)
//!   returns an `Export::Fn` envelope instead of the pair array; a filter with
//!   `history` (`true` or `{ limit?, sinceSequence? }`) returns `{ count,
//!   history: [Entry::HistoryEntryRowType...] }` from the bounded in-memory history
//!   (`History::StoreQuery`). Plain queries are cached by `Cache::KeyOf`
//!   (content fingerprint of the state snapshot + canonical filter +
//!   suppression registry revision + generation); every mutating provider
//!   method calls `Cache::Invalidate`.
//! - History: `SetDiagnostics` records each changed URI's post-update markers,
//!   `ClearDiagnostics` and `DisposeDiagnosticCollection` record each cleared
//!   URI's prior markers (`kind: "clear"`); the store is bounded (256 entries
//!   total, 64 per owner, oldest evicted first).
//! - Telemetry: `SetDiagnostics`, `ClearDiagnostics`, history reads, exports
//!   and non-zero suppression counts emit `otel_event!` events
//!   (`mountain:diagnostics:set`, `mountain:diagnostics:cleared`,
//!   `mountain:diagnostics:history`, `mountain:diagnostics:export`,
//!   `mountain:diagnostics:suppressed`) through the existing gated
//!   `Diagnostics::Emit::EmitEvent` pipe; they compile out without the
//!   `Telemetry` feature and never carry marker messages or URIs.
//!
//! ## Limits
//!
//! - Does not store or compute code actions/quick fixes here: diagnostic
//!   markers keep their `code`/`source` for matching, and quick fixes are
//!   served by the LanguageFeatures code-action provider route
//!   (`language:provideCodeActions`, `MountainProvideCodeActions`, Track
//!   `provideCodeActions` -> `Registry::ProvideCodeActions`).
//! - Inline messages are rendered by the workbench from the marker payloads
//!   already fanned out on `sky://diagnostics/changed`; the provider owns no
//!   inline-message state and emits no inline-message IPC. Suppression comments
//!   in source files are not parsed here.
//! - Remote diagnostics are not relayed by this provider: markers arrive
//!   through the same `SetDiagnostics` path with full remote URI keys, and
//!   `scheme`/`authority`/`workspaceFolder` filters scope them at query time.
//!   No dedicated remote channel, host resolution or cross-host sync exists.
//! - Suppression is a query-time view only and there is no RPC/config route for
//!   the process-wide suppression registry yet; inline `suppress` rules in the
//!   `GetAllDiagnostics` filter are the usable surface.
//! - History is in-memory only (resets on process exit, not persisted or
//!   synced) and is read through the `history` filter key because
//!   `Common::Diagnostic::Manager::DiagnosticManager` has no history/export method; no
//!   undo/redo action is wired to it.
//! - Export returns a deterministic JSON value (no file writes, no timestamp)
//!   and is only reachable through the `export` filter key.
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
//! - Query cache entries are best-effort 64-bit fingerprints, bounded to 64
//!   results, and are invalidated by the provider's own mutations; history and
//!   export queries bypass the cache.

// Quick fixes/code actions are not part of diagnostics storage: they are
// served by the LanguageFeatures code-action provider route
// (`language:provideCodeActions`, `MountainProvideCodeActions`). Implemented
// below: per-owner storage, clear, URI/owner/source/code/tag/scheme/
// authority/workspace-folder filtering, minimum-severity filtering (an object
// filter carrying `severity`, or `minSeverity`, keeps markers at or below that
// level), query-time suppression, bounded history, deterministic
// JSON/summary/SARIF export, content-addressed query caching with explicit
// invalidation, and gated telemetry events. Still pending: workbench-side
// inline messages, source-file suppression comments, a config/RPC route for
// the suppression registry, a dedicated history/export contract method and
// remote-host relay.

#[async_trait]
impl Diagnostic::Manager::DiagnosticManager for MountainEnvironment {

	/// Sets or updates diagnostics for multiple resources from a specific
	/// owner (`OwnerMarkersSet` / `MarkersChanged`). Empty marker arrays or
	/// `None` clear diagnostics for that URI.
	async fn SetDiagnostics(
		&self,

		Owner:String,

		EntriesDTOValue:Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",

			"[DiagnosticProvider] Setting diagnostics for owner: {}",

			Owner
		);

		let Entries = EntriesDTOValue.as_array().ok_or_else(|| {
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName:"EntriesDTOValue".to_string(),
				Reason:"Failed to deserialize diagnostic entries: expected an \
				         array of [uri, markers] entries"
					.to_string(),
			}
		})?;

		let DiagnosticsMap =
			&self.ApplicationState.Feature.Diagnostics.DiagnosticsMap;

		let mut ChangedURIKeys = Vec::new();

		let mut SeenURIs:BBTreeSet<String> = BBTreeSet::new();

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

							BBTreeMap::new(),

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

		// Every mutation invalidates cached query results; the content
		// fingerprint in `Cache::KeyOf` is the second line of defence for
		// state written outside the provider.
		Cache::Invalidate();

		// Build the fan-out from the post-update state so every changed URI
		// carries its exact full marker DTOs (and `[]` for a cleared URI),
		// never a stale partial delta.
		let OwnerMarkers =
			self.ApplicationState.Feature.Diagnostics.GetByOwner(&Owner);

		let ChangedSnapshots:Vec<(String, Vec<MarkerDataDTO>, bool)> =
			ChangedURIKeys
				.iter()
				.map(|URIKey| {
					let Markers =
						OwnerMarkers.get(URIKey).cloned().unwrap_or_default();

					let Truncated = TruncatedURIKeys.contains(URIKey);

					(URIKey.clone(), Markers, Truncated)
				})
				.collect();

		// Bounded history: record the post-update snapshot of every changed
		// URI (empty markers become a `"clear"` entry).
		for (URIKey, Markers, Truncated) in &ChangedSnapshots {
			let Kind = match Markers.is_empty() {
				true => "clear",

				false => "set",
			};

			History::StoreRecord(
				&Owner,

				URIKey,

				Markers.clone(),

				*Truncated,
				Kind,
			);
		}

		let ChangedEntries:Vec<serde_json::Value> = ChangedSnapshots
			.iter()
			.map(|(URIKey, Markers, Truncated)| {
				json!({
					"markers": Markers,
					"truncated": Truncated,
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
			"URIs": ChangedURIKeys,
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

		let ChangedCount = ChangedURIKeys.len().to_string();

		let EntryCount = Entries.len().to_string();

		crate::otel_event!(
			Common::Generated::TelemetrySchema::Event::MountainDiagnosticsSet.ID(),

			&[
				(
					Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsOwner,

					Owner.as_str()
				),

				(
					Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsEntries,

					EntryCount.as_str()
				),

				(
					Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsChangedURIs,

					ChangedCount.as_str()
				),
			]
		);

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
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",

			"[DiagnosticProvider] Clearing all diagnostics for owner: {}",

			Owner
		);

		// Snapshot the owner's prior markers before clearing so history can
		// record what was removed (the event fan-out only carries empties).
		let PriorMarkers =
			self.ApplicationState.Feature.Diagnostics.GetByOwner(&Owner);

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

		Cache::Invalidate();

		for URIKey in &ChangedURIKeys {
			let Markers = PriorMarkers.get(URIKey).cloned().unwrap_or_default();

			History::StoreRecord(&Owner, URIKey, Markers, false, "clear");
		}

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
				"URIs": ChangedURIKeys,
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

		let ClearedURIs = ChangedURIKeys.len().to_string();

		crate::otel_event!(
			Common::Generated::TelemetrySchema::Event::MountainDiagnosticsCleared.ID(),

			&[
				(
					Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsOwner,

					Owner.as_str()
				),

				(
					Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsClearedURIs,

					ClearedURIs.as_str()
				),
			]
		);

		Ok(())
	}

	/// Retrieves diagnostics for the current state, or a history/export view
	/// when the filter asks for one. The historic filter is a resource URI or
	/// an object with `uri`/`severity`/`minSeverity`; the additional filter
	/// keys are documented on `Filter::Spec` and the module header.
	async fn GetAllDiagnostics(
		&self,

		ResourceURIFilterOption:Option<Value>,
	) -> Result<Value, Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",

			"[DiagnosticProvider] Getting all diagnostics with filter: {:?}",

			ResourceURIFilterOption
		);

		let Spec = Filter::Spec::Parse(ResourceURIFilterOption.as_ref())?;

		// History reads bypass the current-state cache and snapshot: history
		// changes independently of the diagnostics map.
		if let Some(HistoryQuery) = &Spec.History {
			let Limit = HistoryQuery.Limit.unwrap_or(50).min(500);

			let Entries = History::StoreQuery(
				Spec.Owners.as_deref(),

				Spec.URIKey.as_deref(),

				HistoryQuery.SinceSequence,

				Limit,
			);

			let Count = Entries.len();

			let CountText = Count.to_string();

			crate::otel_event!(
				Common::Generated::TelemetrySchema::Event::MountainDiagnosticsHistory.ID(),

				&[(
					Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsHistoryEntries,

					CountText.as_str()
				)]
			);

			return Ok(json!({ "count": Count, "history": Entries }));
		}

		// Clone the state snapshot once, owner-sorted (the same ascending
		// owner order the state map uses) so marker aggregation is
		// deterministic and no state lock is held during filtering or
		// serialization.
		let mut Snapshot:Vec<(String, BBTreeMap<String, Vec<MarkerDataDTO>>)> =
			self.ApplicationState
				.Feature
				.Diagnostics
				.GetAll()
				.into_iter()
				.collect();

		Snapshot.sort_by(|Left, Right| Left.0.cmp(&Right.0));

		// Plain current-state queries are content-addressed cached. Export
		// queries bypass the cache so their telemetry always reports live
		// counts.
		let Cacheable = Spec.Export.is_none();

		let CacheKey = match Cacheable {
			true => {
				Some(Cache::KeyOf(
					&Snapshot,

					ResourceURIFilterOption.as_ref(),

					Suppression::Revision(),

					Cache::Generation(),
				))
			},

			false => None,
		};

		if let Some(Key) = CacheKey {
			if let Some(Cached) = Cache::Get(Key) {
				return Ok(Cached);
			}
		}

		let mut ResultMap:BBTreeMap<String, Vec<MarkerDataDTO>> =
			BBTreeMap::new();

		let mut SuppressedCount = 0usize;

		for (Owner, OwnerMap) in &Snapshot {
			for (URIKey, Markers) in OwnerMap.iter() {
				if !Spec.URIMatches(Owner, URIKey) {
					continue;
				}

				let mut Kept:Vec<MarkerDataDTO> = Vec::new();

				for Marker in Markers.iter() {
					if Spec.IsSuppressed(Owner, URIKey, Marker) {
						SuppressedCount += 1;

						continue;
					}

					if Spec.MarkerMatches(Owner, URIKey, Marker) {
						Kept.push(Marker.clone());
					}
				}

				if Kept.is_empty() {
					// Legacy: an explicit `uri` filter reported the resource
					// even when severity filtering removed every marker; keep
					// that behavior unless a new predicate/suppression is on.
					if Spec.URIKey.is_some() && !Spec.DropsEmptyResources() {
						ResultMap.entry(URIKey.clone()).or_default();
					}

					continue;
				}

				ResultMap.entry(URIKey.clone()).or_default().extend(Kept);
			}
		}

		let mut ResultList:Vec<(String, Vec<MarkerDataDTO>)> =
			ResultMap.into_iter().collect();

		ResultList.sort_by(|Left, Right| Left.0.cmp(&Right.0));

		if SuppressedCount > 0 {
			let SuppressedText = SuppressedCount.to_string();

			crate::otel_event!(
				Common::Generated::TelemetrySchema::Event::MountainDiagnosticsSuppressed.ID(),

				&[(
					Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsSuppressedMarkers,

					SuppressedText.as_str()
				)]
			);
		}

		if let Some(Format) = &Spec.Export {
			let ResourcesText = ResultList.len().to_string();

			crate::otel_event!(
				Common::Generated::TelemetrySchema::Event::MountainDiagnosticsExport.ID(),

				&[
					(
						Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsExportFormat,

						Format.AsStr()
					),

					(
						Common::Generated::TelemetrySchema::OTelAttributes::DiagnosticsExportResources,

						ResourcesText.as_str()
					),
				]
			);

			return Ok(Export::Fn(&ResultList, Format));
		}

		let Serialized = serde_json::to_value(&ResultList)
			.map_err(|Error| Error_Common::ErrorCommon::from(Error))?;

		if let Some(Key) = CacheKey {
			Cache::Put(Key, Serialized.clone());
		}

		dev_log!(
			"extensions",

			"[DiagnosticProvider] Returning {} diagnostic collection(s)",

			ResultList.len()
		);

		Ok(Serialized)
	}

	/// Creates a named diagnostic collection and returns its handle.
	async fn CreateDiagnosticCollection(
		&self,

		Name:String,
	) -> Result<u32, Error_Common::ErrorCommon> {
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
	) -> Result<(), Error_Common::ErrorCommon> {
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
				let PriorMarkers =
					self.ApplicationState.Feature.Diagnostics.GetByOwner(Name);

				#[cfg(not(feature = "ReactorDiagnostics"))]
				self.ApplicationState.Feature.Diagnostics.ClearByOwner(Name);

				#[cfg(feature = "ReactorDiagnostics")]
				self.ApplicationState
					.Feature
					.Diagnostics
					.ClearByOwner(Name)
					.await;

				for (URIKey, Markers) in &PriorMarkers {
					History::StoreRecord(
						Name,

						URIKey,

						Markers.clone(),

						false,

						"clear",
					);
				}

				Cache::Invalidate();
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
	) -> Result<Option<DiagnosticCollection>, Error_Common::ErrorCommon> {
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
	) -> Result<Vec<DiagnosticCollection>, Error_Common::ErrorCommon> {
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
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"languages.onDidChangeDiagnostics",

			ListenerHandle,
		);

		Ok(())
	}
}

/// DiagnosticEntryOf.
pub mod DiagnosticEntryOf;

/// Filter: parsed `GetAllDiagnostics` query filter.
pub mod Filter;

/// Suppression: query-time diagnostic suppression rules and registry.
pub mod Suppression;

/// History: bounded in-memory diagnostic history.
pub mod History;

/// Export: deterministic JSON/summary/SARIF export helpers.
pub mod Export;

/// Cache: content-addressed diagnostics query cache.
pub mod Cache;

#[cfg(test)]
mod Test;


use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Common::{
	Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO,
	Diagnostic,
	Diagnostic::{
		DTO::DiagnosticCollection::DTODiagnosticCollection as DiagnosticCollection,
		Manager::DiagnosticManager as _,
	},
	Error::Common as Error_Common,
	IPC::SkyEvent,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use super::super::MountainEnvironment::MountainEnvironment;

use crate::{IPC::SkyEmit::LogSkyEmit, dev_log};

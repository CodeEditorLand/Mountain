//! # ExtensionScanner::ScanAndPopulateExtensions: fill the extension state at boot
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <State>) -> Result<(), Error_Common::Enum>`:
//!   tries the pre-baked extension manifest cache, supplements it with a
//!   background scan of user-writable paths, and otherwise scans all extension
//!   paths into `ScannedExtensions`.
//! - `ScanExtensionsWithRecovery(<ApplicationHandle>, <State>) -> Result<(),
//!   Error_Common::Enum>`: calls `Fn` and retries once when it returns `Err`.
//! - `MUST` swap the scanned map in one `SetAll` and notify `ScanReady` waiters
//!   after the map is installed.
//! - `MUST` bump the getInstalled cache generation after the background
//!   supplement or live scan updates the extension map.
//! - Refuses a cache as truth: a miss or unreadable manifest falls through to
//!   the live scan (mechanism: `match`).
//!
//! ## Limits
//!
//! - `Fn` currently never returns `Err`: per-path scan failures are logged and
//!   counted, so `ScanExtensionsWithRecovery`'s retry is dormant.
//! - The cache hit path returns early when there are no user-writable scan
//!   paths and does not wait for the background supplement.
//!
//! Cohesive mechanism: `ScanExtensionsWithRecovery` wraps `Fn` with one retry.

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use Common::Error::Common as Error_Common;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::{
	ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
	ExtensionManagement,
	IPC::WindServiceHandlers::{
		Extension::NotifyCocoonDeltaExtensions::Fn as NotifyCocoonDeltaExtensions,
		Extensions::ExtensionsGetInstalled::BumpScanGeneration,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Scans the extension directories and populates `ScannedExtensions`, using
/// the pre-baked manifest cache when available.
///
/// # Errors
///
/// The signature allows `Error_Common::Enum`, but the current body logs and
/// counts per-path failures and always returns `Ok(())`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	_State:&crate::ApplicationState::State::ExtensionState::State::State,
) -> Result<(), Error_Common::Enum> {
	dev_log!("extensions", "[ExtensionScanner] Starting extension scan...");

	// --- Fast path: pre-baked manifest cache ---
	// `Rest::Extensions` writes a single JSON blob during `Rest server`, and
	// the build bundles it to `Target/debug/extensions.manifest.json`.
	// Loading it avoids the disk scan and cuts ~1200 ms from boot.
	match std::env::current_exe() {
		Ok(ExecutablePath) => {
			match ExecutablePath.parent() {
				Some(BinaryDir) => {
					let ScanPaths = _State.Registry.GetExtensionScanPaths();

					match super::LoadFromCache::Fn(
						&BinaryDir.to_path_buf(),
						&ScanPaths,
					)
					.await
					{
						Ok(Some(CachedMap)) => {
							dev_log!(
								"extensions",
								"[ExtensionScanner] Cache hit: {} extensions \
								 loaded in <50ms (live scan skipped). State \
								 has {} entries.",
								CachedMap.len(),
								({
									_State.ScannedExtensions.SetAll(CachedMap);

									_State.ScannedExtensions.Count()
								})
							);

							// The pre-baked manifest covers every bundled
							// extension
							// root - enough for the workbench's first
							// getInstalled
							// burst and Cocoon's init payload. Unblock waiters
							// now; the user-path
							// supplement below merges in the background
							// and bumps the getInstalled cache generation when
							// it lands.
							//
							// Bump the generation here too: a
							// `extensions:getInstalled` call that timed out
							// waiting for `ScanReady` before this point
							// cached an empty response under the old
							// generation; without the bump it would stay
							// empty forever.
							BumpScanGeneration();

							_State.ScanReady.notify_waiters();

							// Supplementary live-scan of user-writable paths
							// only. The derived manifest is built at build time
							// from the tree Rest placed plus the user roots,
							// and it covers the bundled trees - but a user who
							// installs an extension after the build is not in
							// it. Without this supplementary scan, the cache
							// hit hides
							// every VSIX-installed extension from the
							// workbench:
							// `extensions:scanUserExtensions` returns 0 and the
							// `@installed` view stays empty.
							//
							// We re-use `Registry.GetExtensionScanPaths()` and
							// filter
							// through `Scanner::IsUserExtensionScanPath` so the
							// classifier and the scan set stay coherent (Lodge
							// override, ~/.fiddee/extensions,
							// ~/.land/extensions).
							// Found entries overwrite cache entries with the
							// same ID
							// - matches stock VS Code semantics where an
							//   installed
							// VSIX shadows a built-in of the same identifier.
							let UserScanPaths:Vec<PathBuf> = _State
								.Registry
								.GetExtensionScanPaths()
								.into_iter()
								.filter(|P| {
									ExtensionManagement::Scanner::IsUserExtensionScanPath(P)
								})
								.collect();

							match UserScanPaths.is_empty() {
								true => return Ok(()),

								false => {},
							}

							dev_log!(
								"extensions",
								"[ExtensionScanner] Cache hit supplement: \
								 live-scanning {} user-writable path(s) in \
								 the background",
								UserScanPaths.len()
							);

							let BackgroundHandle = ApplicationHandle.clone();

							let ScannedExtensions =
								_State.ScannedExtensions.clone();

							tauri::async_runtime::spawn(async move {
								let UserResults =
									futures::future::join_all({ let Eliminated: Vec<_> = UserScanPaths
									.into_iter()
									.map(|Path| {
										let Handle = BackgroundHandle.clone();

										async move {
											let Display = Path.display().to_string();

											match ExtensionManagement::Scanner::ScanDirectoryForExtensions(Handle, Path)
												.await
											{
												Ok(Found) => {
													dev_log!(
														"extensions",

														"[ExtensionScanner] User path '{}' → {} extensions \
														 (supplement)",
														Display,

														Found.len()
													);

													Found
												},

												Err(E) => {
													dev_log!(
														"extensions",

														"warn: [ExtensionScanner] User path '{}' failed (supplement): \
														 {}",
														Display,

														E
													);

													Vec::new()
												},
											}
										}
									})
									.collect(); Eliminated })
										.await;

								let mut Merged:Vec<(
									String,
									ExtensionDescriptionStateDTO,
								)> = Vec::new();

								{
									for Found in UserResults {
										for Extension in Found {
											let Identifier = M!(Extension
												.Identifier
												|> Key("value")
												|> Texted
												|> Map(|Each| Each.to_string())
												|> Default);

											match Identifier.is_empty() {
												true => {},
												false => {
													let _ =
														(&ScannedExtensions
															.ScannedExtensions)
															.insert(
																Identifier
																	.clone(),
																Extension
																	.clone(),
															);

													Merged.push((
														Identifier, Extension,
													));
												},
											}
										}
									}
								}

								dev_log!(
									"extensions",
									"[ExtensionScanner] Cache hit supplement: \
									 merged {} user extension(s) into state",
									Merged.len()
								);

								// Invalidate the per-TypeFilter getInstalled
								// caches:
								// any builtins-only response cached between the
								// early
								// ScanReady notify and this merge is rebuilt
								// from the
								// merged map on the next call.
								BumpScanGeneration();

								match Merged.is_empty() {
									true => return,
									false => {},
								}

								// Cocoon may already have fetched the
								// builtins-only
								// list for its extension registry;
								// $deltaExtensions
								// reconciles it (fire-and-forget, swallowed
								// when
								// Cocoon is not connected yet - the init
								// payload /
								// getAll it fetches later reads the merged
								// map).

								NotifyCocoonDeltaExtensions(
									{
										let Eliminated:Vec<Value> = Merged
											.iter()
											.filter_map(|(_, Description)| {
												serde_json::to_value(
													Description,
												)
												.ok()
											})
											.collect();

										Eliminated
									},
									Vec::new(),
								);

								// Same event the VSIX installer emits - Sky's
								// ExtensionChangeSubscriber refreshes the
								// sidebar so
								// the @installed view picks up the late merge.
								for (Identifier, Description) in &Merged {
									match BackgroundHandle.emit(
										"sky://extensions/installed",
										json!({
											"identifier": Identifier,
											"location": M!(Description
										.ExtensionLocation
										|> Str
										|> Map(str::to_string)
										|> Or_Else(|| M!(Description
											.ExtensionLocation
											|> Key("path")
											|> Texted
											|> Map(str::to_string)))
										|> Default),
											"version": Description.Version,
										}),
									) {
										Ok(()) => {},
										Err(Error) => {
											dev_log!(
												"extensions",
												"warn: [ExtensionScanner] \
												 failed to emit \
												 sky://extensions/installed: \
												 {}",
												Error
											)
										},
									}
								}

								// The stage-2 configuration re-merge ran
								// without these
								// extensions' contributes.configuration
								// defaults; merge once more now that they are
								// in the map.
								match BackgroundHandle
									.try_state::<Arc<ApplicationRunTime>>()
								{
									Some(RunTime) => {
										let Environment =
											RunTime.inner().Environment.clone();

										match crate::Environment::ConfigurationProvider::Loading::Fn(&Environment).await
										{
											Ok(()) => {},
											Err(Error) => {
												dev_log!(
													"extensions",

													"warn: [ExtensionScanner] post-merge configuration re-merge \
													 failed: {}",
													Error
												)
											},
										}
									},
									None => {},
								}
							});

							return Ok(());
						},

						Ok(None) => {
							dev_log!(
								"extensions",
								"[ExtensionScanner] Cache miss - falling back \
								 to live disk scan"
							);
						},

						Err(E) => {
							dev_log!(
								"extensions",
								"warn: [ExtensionScanner] Cache load error: \
								 {}; continuing with live scan",
								E
							);
						},
					}
				},

				None => {},
			}
		},

		Err(_) => {},
	}

	let ScanPaths:Vec<PathBuf> = _State.Registry.GetExtensionScanPaths();

	dev_log!(
		"extensions",
		"[ExtensionScanner] Scanning {} paths in parallel",
		ScanPaths.len()
	);

	// Scan all paths concurrently; each spawns its own tokio task so slow
	// directories (e.g. a network-mounted extensions folder) don't stall the
	// others.

	let Results = futures::future::join_all({
		let Eliminated:Vec<_> = ScanPaths
			.into_iter()
			.map(|Path| {
				let Handle = ApplicationHandle.clone();

				async move {
					let Display = Path.display().to_string();

					match ExtensionManagement::Scanner::ScanDirectoryForExtensions(
					Handle, Path,
				)
				.await
				{
					Ok(Found) => {
						dev_log!(
							"extensions",

							"[ExtensionScanner] Path '{}' → {} extensions",

							Display,

							Found.len()
						);

						(Display, Ok(Found))
					},

					Err(E) => {
						dev_log!(
							"extensions",

							"warn: [ExtensionScanner] Path '{}' failed: {}",

							Display,

							E
						);

						(Display, Err(E))
					},
				}
				}
			})
			.collect();

		Eliminated
	})
	.await;

	let mut All:HashMap<String, ExtensionDescriptionStateDTO> = HashMap::new();

	let mut SuccessfulScans = 0usize;

	let mut FailedScans = 0usize;

	for (_Path, Result) in Results {
		match Result {
			Ok(Found) => {
				SuccessfulScans += 1;

				for Extension in Found {
					let Identifier = M!(Extension
						.Identifier
						|> Key("value")
						|> Texted
						|> Map(|Each| Each.to_string())
						|> Default);

					match Identifier.is_empty() {
						true => {},

						false => {
							All.insert(Identifier, Extension);
						},
					}
				}
			},

			Err(_) => {
				FailedScans += 1;
			},
		}
	}

	// Single-swap replace: build the full map first (above), then take the
	// lock once for a pointer-swap so concurrent GetExtensions calls are not
	// blocked during the N-insert loop (which was previously holding the lock
	// for 100-500 ms on a cold filesystem with 94+ extensions).

	dev_log!(
		"extensions",
		"[ExtensionScanner] Complete: {} extensions ({} paths ok, {} failed). \
		 State has {} entries.",
		All.len(),
		SuccessfulScans,
		FailedScans,
		({
			_State.ScannedExtensions.SetAll(All); // move - no clone needed

			_State.ScannedExtensions.Count()
		})
	);

	// Invalidate any getInstalled responses cached against the previous
	// generation (recovery rescans, repeated calls) before waking waiters so
	// they rebuild from the freshly swapped map.
	BumpScanGeneration();

	// Unblock any callers waiting for the first scan result.
	_State.ScanReady.notify_waiters();

	Ok(())
}

/// Retries `Fn` once on failure.
///
/// # Errors
///
/// Returns the second `Fn` result; the current `Fn` never returns `Err`, so
/// the retry is dormant.
pub(crate) async fn ScanExtensionsWithRecovery(
	ApplicationHandle:AppHandle,

	State:&crate::ApplicationState::State::ExtensionState::State::State,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[ExtensionScanner] Starting robust extension scan..."
	);

	match Fn(ApplicationHandle.clone(), State).await {
		Ok(()) => {
			dev_log!(
				"extensions",
				"[ExtensionScanner] Robust scan completed successfully"
			);

			Ok(())
		},

		Err(Error) => {
			dev_log!(
				"extensions",
				"error: [ExtensionScanner] Scan failed: {}; retrying once",
				Error
			);

			Fn(ApplicationHandle, State).await
		},
	}
}

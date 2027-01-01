//! # ExtensionScanner::ScanAndPopulateExtensions: fill the extension state at boot
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <State>) -> Result<(), Error_Common::Enum>`:
//!   tries the pre-baked extension manifest cache, supplements it with a
//!   background scan of user-writable paths, and otherwise scans all extension
//!   paths into `ScannedExtensions`.
//! - `MUST` skip the pre-baked manifest cache when a launch customises the
//!   extension scan roots or enables the `Test` switch (the cache is a
//!   default-inventory snapshot and would omit admitted test-only built-ins).
//! - `ScanExtensionsWithRecovery(<ApplicationHandle>, <State>) -> Result<(),
//!   Error_Common::Enum>`: calls `Fn` and retries once when it returns `Err`.
//! - `MUST` swap the scanned map in one `SetAll` and notify `ScanReady` waiters
//!   after the map is installed.
//! - `MUST` install the scanned map before any `dev_log!` call: the macro
//!   evaluates its arguments only when the trace tag is enabled (`Trace` unset
//!   disables every tag), so a state update nested in a log argument would be
//!   skipped at runtime.
//! - `MUST` bump the getInstalled cache generation after the background
//!   supplement or live scan updates the extension map.
//! - `MUST` not re-merge configuration after the user-extension supplement:
//!   `ConfigurationProvider::Loading::Load::Fn` builds defaults from the
//!   generated model and never reads `ScannedExtensions`.
//! - `MUST` read the persisted enablement metadata once per scan pass and pass
//!   that snapshot to every directory scan (mechanism: one `Record::All` per
//!   background supplement or live scan, forwarded as `Persisted`).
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

/// Scans the extension directories and populates `ScannedExtensions`, using
/// the pre-baked manifest cache when available.
///
/// # Errors
///
/// The signature allows `Error_Common::Enum`, but the current body logs and
/// counts per-path failures and always returns `Ok(())`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	_State:&crate::ApplicationState::State::ExtensionState::State::ExtensionStateStateRow,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!("extensions", "[ExtensionScanner] Starting extension scan...");

	// --- Fast path: pre-baked manifest cache ---
	// `Rest::Extensions` writes a single JSON blob during `Rest server`, and
	// the build bundles it to `Target/debug/extensions.manifest.json`.
	// Loading it avoids the disk scan and cuts ~1200 ms from boot.
	//
	// The cache is a build-time snapshot of the default built-in and user
	// roots. It cannot describe a launch that customises the extension roots
	// (`--extensions-dir`/`Lodge`, `--extensionDevelopmentPath`/`Probe`,
	// `Extend`, `Ship` or `Skip`): its non-builtin rows point at the build
	// machine's profile (or omit the custom root entirely), so hydrating it
	// would leak the default user directory into an isolated profile and
	// leave custom extensions out of `ScannedExtensions` - and therefore out
	// of `CocoonInitData.json`. Skip the cache for those launches and run the
	// live scan over exactly the roots `ScanPathConfigure` registered.
	let IncludeTestExtensions =
		ExtensionManagement::Scanner::Scan::Policy::IncludeTestExtensions::Fn();

	let UsePrebakedCache =
		!crate::ExtensionManagement::Scanner::Scan::Policy::HasCustomExtensionScanPath::Fn()

			&& !IncludeTestExtensions;

	if !UsePrebakedCache {
		dev_log!(
			"extensions",

			"[ExtensionScanner] Custom extension scan path override or Test \
			 switch active; skipping pre-baked manifest cache and scanning \
			 configured paths live"
		);
	}

	match UsePrebakedCache {
		true => {
			match std::env::current_exe() {
				Ok(ExecutablePath) => {
					match ExecutablePath.parent() {
						Some(BinaryDir) => {
							let ScanPaths =
								_State.Registry.GetExtensionScanPaths();

							match super::LoadFromCache::Fn(
								&BinaryDir.to_path_buf(),

								&ScanPaths,
							)
							.await
							{
								Ok(Some(CachedMap)) => {
									// Install the cached map OUTSIDE
									// `dev_log!`: the macro only evaluates its
									// arguments when the `extensions` trace tag
									// is enabled (`Trace` unset disables every
									// tag), so a `SetAll` nested in a
									// log argument is skipped at runtime and
									// the extension state stays empty.
									let (CachedCount, StateCount) =
										InstallScanned(_State, CachedMap).await;

									dev_log!(
										"extensions",

										"[ExtensionScanner] Cache hit: {} extensions \
								 loaded in <50ms (live scan skipped). State \
								 has {} entries.",
										CachedCount,

										StateCount
									);

									// The pre-baked manifest covers every
									// bundled extension
									// root - enough for the workbench's first
									// getInstalled
									// burst and Cocoon's init payload. Unblock
									// waiters now; the user-path
									// supplement below merges in the background
									// and bumps the getInstalled cache
									// generation when it lands.
									//
									// Bump the generation here too: a
									// `extensions:getInstalled` call that timed
									// out waiting for `ScanReady` before this
									// point cached an empty response under the
									// old generation; without the bump it would
									// stay empty forever.
									BumpScanGeneration();

									_State.ScanReady.notify_waiters();

									// Supplementary live-scan of user-writable
									// paths only. The derived manifest is built
									// at build time from the tree Rest placed
									// plus the user roots, and it covers the
									// bundled trees - but a user who
									// installs an extension after the build is
									// not in it. Without this supplementary
									// scan, the cache hit hides
									// every VSIX-installed extension from the
									// workbench:
									// `extensions:scanUserExtensions` returns 0
									// and the `@installed` view stays empty.
									//
									// We re-use `Registry.
									// GetExtensionScanPaths()` and filter
									// through `Scanner::IsUserExtensionScanPath` so the
									// classifier and the scan set stay coherent
									// (Lodge override, ~/.fiddee/extensions,
									// ~/.land/extensions).
									// Found entries overwrite cache entries
									// with the same ID
									// - matches stock VS Code semantics where
									//   an installed
									// VSIX shadows a built-in of the same
									// identifier.
									let UserScanPaths:Vec<PathBuf> = _State
								.Registry
								.GetExtensionScanPaths()
								.into_iter()
								.filter(|P| {
									ExtensionManagement::Scanner::Scan::Directory::IsUserExtensionScanPath::Fn(P)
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

									let BackgroundHandle =
										ApplicationHandle.clone();

									let ScannedExtensions =
										_State.ScannedExtensions.clone();

									Hosted::Execution::Spawn::Tauri(Hosted::Execution::Lane::ExecutionLane::Background, async move {
										// One metadata snapshot for every
										// user-writable root scanned in this
										// pass; each directory scan overlays
										// the same persisted entries instead
										// of re-opening the store.
										let Persisted =
											crate::ExtensionManagement::Enablement::Metadata::Record::All::Fn();

										let UserResults =
									futures::future::join_all({ let Eliminated: Vec<_> = UserScanPaths
									.into_iter()
									.map(|Path| {
										let Handle = BackgroundHandle.clone();

										let Persisted = &Persisted;

										async move {
											let Display = Path.display().to_string();

											match ExtensionManagement::Scanner::Scan::Directory::ScanDirectoryForExtensions::Fn(Handle, Path, Persisted)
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

													match Identifier.is_empty()

													{
														true => {},
														false => {
															#[cfg(not(
														feature = "ReactorExtensionState"
													))]
													let _ =
														(&ScannedExtensions
															.ScannedExtensions)
															.insert(
																Identifier
																	.clone(),
																Extension
																	.clone(),
															);

															#[cfg(
																feature = "ReactorExtensionState"
															)]
															ScannedExtensions
																.AddOrUpdate(
																	Identifier
																		.clone(
																		),
																	Extension
																		.clone(
																		),
																)
																.await;

															Merged.push((
																Identifier,
																Extension,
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

										// Invalidate the per-TypeFilter
										// getInstalled caches:
										// any builtins-only response cached
										// between the early
										// ScanReady notify and this merge is
										// rebuilt from the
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
										// reconciles it (fire-and-forget,
										// swallowed when
										// Cocoon is not connected yet - the
										// init payload /
										// getAll it fetches later reads the
										// merged map).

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

									crate::Environment::LanguageFeatureProvider::State::LanguageIDsOf::Fn(
										&ScannedExtensions,
									),
								);

										// Same event the VSIX installer emits -
										// Sky's ExtensionChangeSubscriber
										// refreshes the sidebar so
										// the @installed view picks up the late
										// merge.
										for (Identifier, Description) in &Merged
										{
											match BackgroundHandle.emit(
										"sky://extensions/installed",

										json!({
											"identifier": Identifier,
											"location": crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationURI::Fn(&Description.ExtensionLocation).unwrap_or_default(),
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

										// Configuration defaults come from the
										// generated model, not
										// `ScannedExtensions`, so the late
										// user-extension supplement needs no
										// configuration re-merge.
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
		},

		false => {},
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

	// One persisted-metadata snapshot for the whole live scan pass: every
	// directory scan overlays the same entries instead of re-opening and
	// re-parsing the store once per root.
	let Persisted =
		crate::ExtensionManagement::Enablement::Metadata::Record::All::Fn();

	let Results = futures::future::join_all({
		let Eliminated:Vec<_> = ScanPaths
			.into_iter()
			.map(|Path| {
				let Handle = ApplicationHandle.clone();

				let Persisted = &Persisted;

				async move {
					let Display = Path.display().to_string();

					match ExtensionManagement::Scanner::Scan::Directory::ScanDirectoryForExtensions::Fn(
					Handle, Path, Persisted,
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

	let mut All:BBTreeMap<String, ExtensionDescriptionStateDTO> = BBTreeMap::new();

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

	// Install the scanned map OUTSIDE `dev_log!` for the same reason as the
	// cache-hit path: log arguments are only evaluated when the tag is
	// enabled, and extension discovery must not depend on `Trace`.
	let (ScannedCount, StateCount) = InstallScanned(_State, All).await;

	dev_log!(
		"extensions",
		"[ExtensionScanner] Complete: {} extensions ({} paths ok, {} failed). \
		 State has {} entries.",
		ScannedCount,
		SuccessfulScans,
		FailedScans,
		StateCount
	);

	// Invalidate any getInstalled responses cached against the previous
	// generation (recovery rescans, repeated calls) before waking waiters so
	// they rebuild from the freshly swapped map.
	BumpScanGeneration();

	// Unblock any callers waiting for the first scan result.
	_State.ScanReady.notify_waiters();

	Ok(())
}

/// Installs a scanned extension map into the state and returns
/// `(installed, state_count)`.
///
/// Kept as a plain function so the state update can never be swallowed by a
/// disabled `dev_log!` argument tuple.
async fn InstallScanned(
	State:&crate::ApplicationState::State::ExtensionState::State::ExtensionStateStateRow,

	Extensions:BBTreeMap<String, ExtensionDescriptionStateDTO>,
) -> (usize, usize) {
	let Installed = Extensions.len();

	#[cfg(not(feature = "ReactorExtensionState"))]
	State.ScannedExtensions.SetAll(Extensions);

	#[cfg(feature = "ReactorExtensionState")]
	State.ScannedExtensions.SetAll(Extensions).await;

	(Installed, State.ScannedExtensions.Count())
}

#[cfg(test)]
mod Test;

pub(crate) mod ScanExtensionsWithRecovery;

use std::path::PathBuf;

use Common::Error::Common as Error_Common;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement,
	IPC::WindServiceHandlers::ExtensionManagement::{
		Extension::NotifyCocoonDeltaExtensions::Fn::Fn as NotifyCocoonDeltaExtensions,
		Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration::Fn as BumpScanGeneration,
	},
	dev_log,
};

use bbtree::unsync::BBTreeMap;

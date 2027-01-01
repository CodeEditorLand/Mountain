//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider: leaf

#[async_trait]
impl Workspace::Provider::WorkspaceProviderTrait for MountainEnvironment {
	/// Retrieves information about all currently open workspace folders.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn GetWorkSpaceFoldersInfo(
		&self,
	) -> Result<Vec<(Url, String, usize)>, Error_Common::ErrorCommon> {
		dev_log!(
			"workspaces",
			"[WorkspaceProvider] Getting workspace folders info."
		);

		let FoldersGuard =
			self.ApplicationState.Workspace.GetWorkSpaceFolders();

		Ok(FoldersGuard
			.iter()
			.map(|f| (f.URI.clone(), f.Name.clone(), f.Index))
			.collect())
	}

	/// Retrieves information for the specific workspace folder that contains a
	/// given URI.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn GetWorkSpaceFolderInfo(
		&self,

		URIToMatch:Url,
	) -> Result<Option<(Url, String, usize)>, Error_Common::ErrorCommon> {
		let FoldersGuard =
			self.ApplicationState.Workspace.GetWorkSpaceFolders();

		for Folder in FoldersGuard.iter() {
			if URIStartsWithFolder(&URIToMatch, &Folder.URI) {
				return Ok(Some((
					Folder.URI.clone(),
					Folder.Name.clone(),
					Folder.Index,
				)));
			}
		}

		Ok(None)
	}

	/// Gets the name of the current workspace.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn GetWorkSpaceName(
		&self,
	) -> Result<Option<String>, Error_Common::ErrorCommon> {
		// Prefer the `.code-workspace` file stem (for example `smoketest` for
		// `smoketest.code-workspace`), matching VS Code's workspace label and
		// the title the workbench derives from the configuration path.
		if let Some(ConfigurationPath) =
			self.ApplicationState.Workspace.GetConfigurationPath()
		{
			if let Some(Stem) =
				ConfigurationPath.file_stem().and_then(|Stem| Stem.to_str())
			{
				if !Stem.is_empty() {
					return Ok(Some(Stem.to_string()));
				}
			}
		}

		// Single-folder mode: the first folder's display name.
		let Folders = self.ApplicationState.Workspace.GetWorkSpaceFolders();

		if let Some(First) = Folders.first() {
			let Name = First.GetDisplayName();

			if !Name.is_empty() {
				return Ok(Some(Name));
			}
		}

		Ok(None)
	}

	/// Gets the path to the workspace configuration file (`.code-workspace`).
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn GetWorkSpaceConfigurationPath(
		&self,
	) -> Result<Option<PathBuf>, Error_Common::ErrorCommon> {
		Ok(self.ApplicationState.Workspace.GetConfigurationPath().clone())
	}

	/// Checks if the current workspace is trusted.
	///
	/// Hydrates an explicit persisted decision from global storage (key
	/// `workspace.trust.<workspaceIdentifier>`) before answering, so a
	/// persisted denial overrides the default trust flag.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn IsWorkSpaceTrusted(&self) -> Result<bool, Error_Common::ErrorCommon> {
		let Current = self.ApplicationState.Workspace.GetTrustStatus();

		match LoadPersistedWorkspaceTrust(self).await {
			Some(Persisted) => {
				if Persisted != Current {
					#[cfg(not(feature = "ReactorWorkspaceState"))]
					self.ApplicationState.Workspace.SetTrustStatus(Persisted);

					#[cfg(feature = "ReactorWorkspaceState")]
					self.ApplicationState
						.Workspace
						.SetTrustStatus(Persisted)
						.await;

					if Persisted {
						#[cfg(feature = "ReactorBestEffort")]
						{
							crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
								"cocoon-main",

								&("$onDidGrantWorkspaceTrust".to_string()),

								serde_json::json!({}),
							);
						}

						#[cfg(not(feature = "ReactorBestEffort"))]
						{
							match Vine::Client::Dispatch::SendNotification::Fn(
								"cocoon-main".to_string(),

								"$onDidGrantWorkspaceTrust".to_string(),

								serde_json::json!({}),
							)
							.await
							{
								Ok(()) => {},

								Err(Error) => {
									crate::dev_log!(
										"ipc",

										"warn: [SkyEmit] Cocoon notification failed: {:?}",

										Error
									);
								},
							}
						}
					}

					#[cfg(feature = "ReactorBestEffort")]
					{
						crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
							"cocoon-main",

							&("$onDidChangeWorkspaceTrustedFolders".to_string()),

							serde_json::json!({ "trusted": Persisted }),
						);
					}

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$onDidChangeWorkspaceTrustedFolders"
							.to_string(),

							serde_json::json!({ "trusted": Persisted }),
						)
						.await
						{
							Ok(()) => {},

							Err(Error) => {
								crate::dev_log!(
									"ipc",

									"warn: [SkyEmit] Cocoon notification failed: {:?}",

									Error
								);
							},
						}
					}
				}

				Ok(Persisted)
			},

			None => Ok(Current),
		}
	}

	/// Prompts the user to trust the current workspace.
	///
	/// Returns `Ok(true)` without prompting when the workspace is already
	/// trusted. Otherwise shows a message with the caller's `message` and
	/// `buttons` (VS Code `WorkspaceTrustRequestOptions` shape; each button
	/// keeps its `label` and optional `type`), stores the answer in
	/// `WorkspaceState`, persists it to global storage, emits
	/// `sky://workspace/trustChanged` and returns it. An explicit persisted
	/// decision is hydrated before the already-trusted check.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the prompt
	/// cannot be shown or times out.
	async fn RequestWorkSpaceTrust(
		&self,

		Options:Option<Value>,
	) -> Result<bool, Error_Common::ErrorCommon> {
		// An explicit persisted decision overrides the default trust flag
		// (for example the desktop app's boot-time `true`). Without one, keep
		// the in-memory value.
		let BeforeHydration = self.ApplicationState.Workspace.GetTrustStatus();

		if let Some(Persisted) = LoadPersistedWorkspaceTrust(self).await {
			if Persisted != BeforeHydration {
				#[cfg(not(feature = "ReactorWorkspaceState"))]
				self.ApplicationState.Workspace.SetTrustStatus(Persisted);

				#[cfg(feature = "ReactorWorkspaceState")]
				self.ApplicationState.Workspace.SetTrustStatus(Persisted).await;

				if Persisted {
					#[cfg(feature = "ReactorBestEffort")]
					{
						crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
							"cocoon-main",

							&("$onDidGrantWorkspaceTrust".to_string()),

							serde_json::json!({}),
						);
					}

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$onDidGrantWorkspaceTrust".to_string(),

							serde_json::json!({}),
						)
						.await
						{
							Ok(()) => {},

							Err(Error) => {
								crate::dev_log!(
									"ipc",

									"warn: [SkyEmit] Cocoon notification failed: {:?}",

									Error
								);
							},
						}
					}
				}

				#[cfg(feature = "ReactorBestEffort")]
				{
					crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
						"cocoon-main",

						&("$onDidChangeWorkspaceTrustedFolders".to_string()),

						serde_json::json!({ "trusted": Persisted }),
					);
				}

				#[cfg(not(feature = "ReactorBestEffort"))]
				{
					match Vine::Client::Dispatch::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$onDidChangeWorkspaceTrustedFolders".to_string(),
						serde_json::json!({ "trusted": Persisted }),
					)
					.await
					{
						Ok(()) => {},

						Err(Error) => {
							crate::dev_log!(
								"ipc",
								"warn: [SkyEmit] Cocoon notification failed: {:?}",
								Error
							);
						},
					}
				}
			}
		}

		// Remember the decision before prompting so the extension-host trust
		// notifications fire only on an actual transition.
		let WasTrusted = self.ApplicationState.Workspace.GetTrustStatus();

		if self.ApplicationState.Workspace.GetTrustStatus() {
			dev_log!(
				"workspaces",
				"[WorkspaceProvider] RequestWorkSpaceTrust: workspace already \
				 trusted"
			);

			return Ok(true);
		}

		let Message = Options
			.as_ref()
			.and_then(|Each| Each.get("message"))
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())
			.unwrap_or(
				"Do you trust the authors of the files in this workspace?",
			)
			.to_string();

		// VS Code `WorkspaceTrustRequestOptions.buttons`: `[{label, type}]`
		// where `type` is `Continue` (grant trust) or `Cancel`. Keep the
		// label as the action title (Sky resolves the clicked title) and the
		// type so the answer maps back to a boolean.
		let mut Actions:Vec<Value> = Vec::new();

		if let Some(Buttons) = Options
			.as_ref()
			.and_then(|Each| Each.get("buttons"))
			.and_then(Value::as_array)
		{
			for Button in Buttons {
				let Some(Label) = Button
					.get("label")
					.and_then(Value::as_str)
					.or_else(|| Button.as_str())
				else {
					continue;
				};

				let mut Action = serde_json::Map::new();

				Action.insert(
					"title".to_string(),
					Value::String(Label.to_string()),
				);

				if let Some(Kind) = Button.get("type") {
					Action.insert("type".to_string(), Kind.clone());
				}

				Actions.push(Value::Object(Action));
			}
		}

		if Actions.is_empty() {
			Actions = vec![
				serde_json::json!({ "title": "Trust Workspace", "type": "Continue" }),
				serde_json::json!({ "title": "Don't Trust", "type": "Cancel" }),
			];
		}

		// The first button (or a `Continue`-typed button) grants trust; a
		// dismissed prompt or a `Cancel` button denies it.
		let Trusted = match self
			.ShowMessage(
				Severity::DTOSeverityEnum::Info,
				Message,
				Some(serde_json::json!({
					"actions": Actions.clone(),
					"modal": true,
				})),
			)
			.await?
		{
			Some(Title) => {
				match Actions.iter().find(|Action| {
					Action.get("title").and_then(Value::as_str)
						== Some(Title.as_str())
				}) {
					Some(Action) => {
						Action
							.get("type")
							.and_then(Value::as_str)
							.map(|Kind| !Kind.eq_ignore_ascii_case("Cancel"))
							.unwrap_or(true)
					},

					None => false,
				}
			},

			None => false,
		};

		#[cfg(not(feature = "ReactorWorkspaceState"))]
		self.ApplicationState.Workspace.SetTrustStatus(Trusted);

		#[cfg(feature = "ReactorWorkspaceState")]
		self.ApplicationState.Workspace.SetTrustStatus(Trusted).await;

		PersistWorkspaceTrust(self, Trusted).await;

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			"sky://workspace/trustChanged",
			serde_json::json!({ "trusted": Trusted }),
		);

		if Trusted != WasTrusted {
			// Mirror the transition to the extension host.
			// `$onDidGrantWorkspaceTrust` fires only when trust is granted
			// (false -> true); `$onDidChangeWorkspaceTrustedFolders` fires on
			// every trust change.
			if Trusted {
				#[cfg(feature = "ReactorBestEffort")]
				{
					crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
						"cocoon-main",

						&("$onDidGrantWorkspaceTrust".to_string()),

						serde_json::json!({}),
					);
				}

				#[cfg(not(feature = "ReactorBestEffort"))]
				{
					match Vine::Client::Dispatch::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$onDidGrantWorkspaceTrust".to_string(),
						serde_json::json!({}),
					)
					.await
					{
						Ok(()) => {},

						Err(Error) => {
							crate::dev_log!(
								"ipc",
								"warn: [SkyEmit] Cocoon notification failed: {:?}",
								Error
							);
						},
					}
				}
			}

			#[cfg(feature = "ReactorBestEffort")]
			{
				crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
					"cocoon-main",

					&("$onDidChangeWorkspaceTrustedFolders".to_string()),

					serde_json::json!({ "trusted": Trusted }),
				);
			}

			#[cfg(not(feature = "ReactorBestEffort"))]
			{
				match Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),
					"$onDidChangeWorkspaceTrustedFolders".to_string(),
					serde_json::json!({ "trusted": Trusted }),
				)
				.await
				{
					Ok(()) => {},

					Err(Error) => {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] Cocoon notification failed: {:?}",
							Error
						);
					},
				}
			}
		}

		dev_log!(
			"workspaces",
			"[WorkspaceProvider] RequestWorkSpaceTrust: user answered \
			 trusted={}",
			Trusted
		);

		use Common::UserInterface::{DTO::Severity, Provider::UserInterfaceProviderTrait as _};
		use tauri::Emitter;

		Ok(Trusted)
	}

	/// Finds files in the workspace matching the specified query.
	///
	/// Uses `ignore::WalkBuilder::build_parallel()` to walk every
	/// registered workspace folder on OS threads, respecting
	/// `.gitignore` / `.ignore` / `.git/info/exclude` when
	/// `UseIgnoreFiles` is true. Matches each entry's relative path
	/// against `IncludePatternDTO` (glob), filters hidden entries via
	/// `.hidden(true)`, and follows symlinks only when `FollowSymlinks`
	/// is true. Returns `file://` URIs capped at `MaxResults` (default
	/// 10_000); results are not deduplicated across overlapping roots.
	///
	/// `IncludePatternDTO` accepts:
	///   - String: bare glob (`"**/*.rs"`)
	///   - `{ pattern: "..." }`: structured form
	///   - `{ base, pattern }`: VS Code RelativePattern shape (base restricts
	///     the walk to that subfolder; falls back to all workspace folders if
	///     `base` doesn't resolve to a known folder)
	///
	/// `ExcludePatternDTO` follows the same shapes; null/missing
	/// disables the exclude phase.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::InvalidArgument` for an invalid include or
	/// exclude glob, and `Error_Common::Enum::Unknown` if the result buffer has
	/// outstanding references.
	async fn FindFilesInWorkSpace(
		&self,

		IncludePatternDTO:Value,

		ExcludePatternDTO:Option<Value>,

		MaxResults:Option<usize>,

		UseIgnoreFiles:bool,

		FollowSymlinks:bool,
	) -> Result<Vec<Url>, Error_Common::ErrorCommon> {
		dev_log!(
			"workspaces",
			"[WorkspaceProvider] FindFilesInWorkSpace called"
		);

		let IncludePattern = match ExtractGlobPattern::Fn(&IncludePatternDTO) {
			Some(P) if !P.is_empty() => P,

			_ => {
				dev_log!(
					"workspaces",
					"[FindFilesInWorkSpace] empty include pattern → []"
				);

				return Ok(Vec::new());
			},
		};

		// Diagnostic: capture the actual include pattern + the input
		// DTO shape so the log makes the "every findFiles returns 0"
		// pattern debuggable. The pattern is the most common source
		// of zero-results - VS Code's internal callers sometimes pass
		// a `RelativePattern` whose `pattern` is `**/*.json` plus a
		// `base` that doesn't intersect any workspace folder, which
		// silently falls through to the all-folders walk but with a
		// pattern like `/**/*.json` (leading slash) that globset
		// then fails to match against the relative paths produced by
		// `Path.strip_prefix(...)`.
		dev_log!(
			"workspaces",
			"[FindFilesInWorkSpace] include={} dto_shape={}",
			IncludePattern,
			if IncludePatternDTO.is_string() {
				"string"
			} else if IncludePatternDTO.is_object() {
				"object"
			} else if IncludePatternDTO.is_null() {
				"null"
			} else {
				"other"
			}
		);

		let ExcludePattern = ExcludePatternDTO
			.as_ref()
			.and_then(ExtractGlobPattern::Fn)
			.filter(|P| !P.is_empty());

		let Cap = MaxResults.unwrap_or(10_000).max(1);

		let IncludeMatcher = GlobBuilder::new(&IncludePattern)
			.literal_separator(false)
			.build()
			.map(|G| G.compile_matcher())
			.map_err(|Error| {
				Error_Common::ErrorCommon::InvalidArgument {
					ArgumentName:"IncludePattern".into(),
					Reason:Error.to_string(),
				}
			})?;

		let ExcludeMatcher = match &ExcludePattern {
			Some(P) => {
				Some(
					GlobBuilder::new(P)
						.literal_separator(false)
						.build()
						.map(|G| G.compile_matcher())
						.map_err(|Error| {
							Error_Common::ErrorCommon::InvalidArgument {
								ArgumentName:"ExcludePattern".into(),
								Reason:Error.to_string(),
							}
						})?,
				)
			},

			None => None,
		};

		// Optional `base` from a RelativePattern restricts the walk to
		// a subfolder. Resolved against any registered workspace
		// folder; if it doesn't match, walk all folders (matches
		// VS Code's behaviour).
		let RestrictBase = ExtractRelativeBase::Fn(&IncludePatternDTO);

		let Folders:Vec<PathBuf> = self
			.ApplicationState
			.Workspace
			.GetWorkSpaceFolders()
			.iter()
			.filter_map(|Folder| Folder.URI.to_file_path().ok())
			.collect();

		// An explicit RelativePattern `base` (folder query root) is an
		// authoritative walk root even when Mountain's workspace folders are
		// empty or unsynced (a `?folder=` launch opens a folder the renderer
		// passes in `folderQueries`). Without a base, empty workspace folders
		// still return no results.
		let WalkRoots:Vec<PathBuf> = match &RestrictBase {
			Some(Base) => {
				let BasePath = PathBuf::from(Base);

				if BasePath.exists()
					|| Folders.iter().any(|F| {
						BasePath.starts_with(F) || F.starts_with(&BasePath)
					})
				{
					vec![BasePath]
				} else {
					Folders.clone()
				}
			},

			None => Folders.clone(),
		};

		if WalkRoots.is_empty() {
			dev_log!(
				"workspaces",
				"[FindFilesInWorkSpace] no workspace folders → []"
			);

			return Ok(Vec::new());
		}

		// Cache lookup: return a clone of the stored result when the same
		// (folders, include, exclude, cap, flags) tuple was walked within
		// the TTL window. The workbench fires findFiles repeatedly during
		// Cmd+P typing - serving the second-and-later calls from cache
		// drops the per-keystroke latency from "walk the tree" to a
		// BBTreeMap lookup.
		let CacheKey = FindFilesCacheKey {
			Cap,

			Exclude:ExcludePattern.clone(),

			Folders:WalkRoots.clone(),

			FollowSymlinks,

			Include:IncludePattern.clone(),

			RestrictBase:RestrictBase.clone(),

			UseIgnoreFiles,
		};

		match FindFilesCacheGet(&CacheKey) {
			Some(Cached) => {
				dev_log!(
					"workspaces",
					"[FindFilesInWorkSpace] cache hit → {} match(es)",
					Cached.len()
				);

				return Ok(Cached);
			},

			None => {},
		}

		// Single-flight: if another caller is already walking for this
		// exact key, register as a follower and await the leader's
		// completion notify, then read the freshly-populated cache.
		// Otherwise we ARE the leader and proceed with the walk; on
		// completion we wake all waiters.
		// Lock-scope is restructured into an enum return so the
		// std::sync::MutexGuard is fully dropped BEFORE any `.await`
		// in either branch - otherwise the future is `!Send` and
		// tokio refuses to spawn it across worker threads.
		enum SingleFlightRole {
			Follower(Arc<Notify>),

			Leader(Arc<Notify>),
		}

		let LeaderNotify = Arc::new(Notify::new());

		let LeaderNotify:Arc<Notify> = match {
			let Eliminated:SingleFlightRole = {
				let Existing = match FindFilesInFlight().lock() {
					Ok(mut Guard) => {
						match Guard.get(&CacheKey) {
							Some(Existing) => Some(Existing.clone()),

							None => {
								let _ = Guard.insert(
									CacheKey.clone(),
									LeaderNotify.clone(),
								);

								None
							},
						}
					},

					Err(_) => None,
				};

				match Existing {
					Some(Existing) => SingleFlightRole::Follower(Existing),

					None => SingleFlightRole::Leader(LeaderNotify),
				}
			};

			Eliminated
		} {
			SingleFlightRole::Follower(WaitNotify) => {
				dev_log!(
					"workspaces",
					"[FindFilesInWorkSpace] singleflight wait - leader walk \
					 in progress for include={}",
					IncludePattern
				);

				WaitNotify.notified().await;

				return Ok(M!(FindFilesCacheGet(&CacheKey) |> Default));
			},

			SingleFlightRole::Leader(N) => N,
		};

		// Defensive: if anything between here and the cache-put panics
		// or returns Err, waiters would block forever. Guard with a
		// drop-time notify-and-remove via a small RAII helper.
		struct LeaderGuard {
			Key:FindFilesCacheKey,

			Notify:Arc<Notify>,

			Completed:bool,
		}

		impl Drop for LeaderGuard {
			fn drop(&mut self) {
				if !self.Completed {
					if let Ok(mut Guard) = FindFilesInFlight().lock() {
						let _ = Guard.remove(&self.Key);
					}

					self.Notify.notify_waiters();
				}
			}
		}

		let mut Leader = LeaderGuard {
			Completed:false,

			Key:CacheKey.clone(),

			Notify:LeaderNotify,
		};

		let Results:Arc<Mutex<Vec<Url>>> =
			Arc::new(Mutex::new(Vec::with_capacity(Cap.min(1024))));

		let Cap = Cap;

		for Root in WalkRoots {
			if M!(Locked(Results)).len() >= Cap {
				break;
			}

			let RootForRel = Root.clone();

			let IncludeMatcher = IncludeMatcher.clone();

			let ExcludeMatcher = ExcludeMatcher.clone();

			let ResultsArc = Results.clone();

			let mut Builder = WalkBuilder::new(&Root);

			Builder
				.standard_filters(UseIgnoreFiles)
				.git_ignore(UseIgnoreFiles)
				.git_global(UseIgnoreFiles)
				.git_exclude(UseIgnoreFiles)
				.ignore(UseIgnoreFiles)
				.parents(UseIgnoreFiles)
				.follow_links(FollowSymlinks)
				.hidden(true);

			Builder.build_parallel().run(|| {
				let RootForRel = RootForRel.clone();

				let IncludeMatcher = IncludeMatcher.clone();

				let ExcludeMatcher = ExcludeMatcher.clone();

				let ResultsArc = ResultsArc.clone();

				Box::new(move |EntryResult| {
					if ResultsArc
						.lock()
						.unwrap_or_else(Hosted::Poison::Recover::Fn)
						.len()
						>= Cap
					{
						return ignore::WalkState::Quit;
					}

					let Entry = M!(Take_Ok_Or(
						EntryResult,
						E,
						_,
						return ignore::WalkState::Continue
					));

					if !Entry.file_type().map(|T| T.is_file()).unwrap_or(false)
					{
						return ignore::WalkState::Continue;
					}

					let Path = Entry.path();

					let Relative = match Path.strip_prefix(&RootForRel) {
						Ok(R) => Hosted::Path::Slash::Fn(&R.to_string_lossy()),
						Err(_) => M!(Path |> Lossy),
					};

					match &ExcludeMatcher {
						Some(Excl) => {
							if Excl.is_match(&Relative) {
								return ignore::WalkState::Continue;
							}
						},

						None => {},
					}

					if !IncludeMatcher.is_match(&Relative) {
						return ignore::WalkState::Continue;
					}

					match Url::from_file_path(Path) {
						Ok(FileURL) => {
							let mut Guard = M!(Take_Ok_Or(
								ResultsArc.lock(),
								G,
								_,
								return ignore::WalkState::Quit
							));

							if Guard.len() < Cap {
								Guard.push(FileURL);
							}

							if Guard.len() >= Cap {
								return ignore::WalkState::Quit;
							}
						},

						Err(_) => {},
					}

					ignore::WalkState::Continue
				})
			});
		}

		// The ignore walker is parallel, so its push order is scheduling order;
		// sort the final URI list so callers and the cache see a deterministic
		// result.
		let mut Final = Arc::try_unwrap(Results)
			.map_err(|_| {
				Error_Common::ErrorCommon::Unknown {
					Description:"FindFilesInWorkSpace: result Arc had \
					             outstanding refs"
						.into(),
				}
			})?
			.into_inner()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Final.sort_by(|A, B| A.as_str().cmp(B.as_str()));

		// Overlapping walk roots (multi-root workspaces, a `base` that is
		// nested inside a folder) can yield the same file twice; collapse
		// duplicates after the sort so callers see one URI per file.
		Final.dedup_by(|A, B| A.as_str() == B.as_str());

		dev_log!(
			"workspaces",
			"[FindFilesInWorkSpace] returned {} match(es) include={} \
			 exclude={:?} roots={}",
			Final.len(),
			IncludePattern,
			ExcludePattern,
			CacheKey.Folders.len()
		);

		FindFilesCachePut(CacheKey.clone(), Final.clone());

		// Successful walk + cache put: clear the in-flight entry and
		// wake any followers BEFORE the LeaderGuard drop fires so
		// followers see `Completed=true` and skip the drop-time
		// fallback path.
		{
			if let Ok(mut Guard) = FindFilesInFlight().lock() {
				let _ = Guard.remove(&CacheKey);
			}

			Leader.Notify.notify_waiters();

			Leader.Completed = true;
		}

		Ok(Final)
	}

	/// Opens a file in the editor by emitting the same
	/// `sky://editor/openDocument` event the workbench's
	/// `IEditorService.openEditor(uri)` path produces. Sky's bridge
	/// listens on this event and forwards through to the live
	/// `__CEL_SERVICES__.Commands.executeCommand("vscode.open", ...)`
	/// inside the Output workbench bundle, which is what actually
	/// surfaces the file in the editor area.
	///
	/// Path resolution: accepts an absolute path (already a `PathBuf`).
	/// Constructs a `file://` URI via `URL::from_file_path` for
	/// proper percent-encoding of unicode / special chars; falls
	/// back to a manual prefix for relative paths (rare; Mountain
	/// callers always pass absolute paths via the trait).
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit
	/// fails.
	async fn OpenFile(&self, path:PathBuf) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"workspaces",
			"[WorkspaceProvider] OpenFile called for: {:?}",
			path
		);

		self.ApplicationHandle
			.emit(
				"sky://editor/openDocument",
				serde_json::json!({
							"uri": (match Url::from_file_path(&path) {
					Ok(U) => U.to_string(),

					Err(_) => {
						Hosted::URL::File::Fn(&path.to_string_lossy())
					},
				}),
							"viewColumn": null,
						}),
			)
			.map_err(|Error| {
				Error_Common::ErrorCommon::UserInterfaceInteraction {
					Reason:Error.to_string(),
				}
			})?;

		Ok(())
	}

	/// Returns the workspace configuration file as a `file://` URL, if any.
	async fn GetWorkSpaceFile(
		&self,
	) -> Result<Option<Url>, Error_Common::ErrorCommon> {
		Ok(self
			.ApplicationState
			.Workspace
			.GetConfigurationPath()
			.and_then(|Path| Url::from_file_path(Path).ok()))
	}

	/// Returns the single workspace folder's native path, if there is exactly
	/// one folder. The folder is selected through `GetWorkspaceScope` with no
	/// configuration, so the single-folder scope rule lives in one place.
	async fn GetRootPath(&self) -> Result<Option<String>, Error_Common::ErrorCommon> {
		let Folders = self.ApplicationState.Workspace.GetWorkSpaceFolders();

		Ok(crate::Environment::Workspace::WorkspaceProvider::GetRootPath::Fn(
			&Folders,
		))
	}

	/// Returns the open documents from the document mirror as JSON values.
	async fn GetTextDocuments(&self) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		let Documents = self.ApplicationState.Feature.Documents.GetAll();

		Ok(Documents
			.into_values()
			.map(|Document| {
				serde_json::to_value(Document).unwrap_or(Value::Null)
			})
			.collect())
	}

	/// Returns the workspace folder containing `URI` as `{ uri, name, index }`.
	async fn GetWorkSpaceFolder(
		&self,

		URI:Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		let Info = self.GetWorkSpaceFolderInfo(URI).await?;

		Ok(Info.map(|(FolderURI, Name, Index)| {
			json!({
				"index": Index,
				"name": Name,
				"uri": FolderURI.to_string(),
			})
		}))
	}

	/// Returns `URI` relative to its workspace folder, optionally prefixed
	/// with the folder name.
	async fn AsRelativePath(
		&self,

		URI:Url,

		IncludeWorkspaceFolder:bool,
	) -> Result<String, Error_Common::ErrorCommon> {
		let Folders = self.ApplicationState.Workspace.GetWorkSpaceFolders();

		let Info = self.GetWorkSpaceFolderInfo(URI.clone()).await?;

		let Relative = match (&Info, URI.to_file_path()) {
			(Some((FolderURI, ..)), Ok(FilePath)) => {
				match FolderURI.to_file_path() {
					Ok(FolderPath) => {
						match FilePath.strip_prefix(&FolderPath) {
							Ok(Rel) => {
								Hosted::Path::Slash::Fn(&Rel.to_string_lossy())
							},

							Err(_) => {
								Hosted::Path::Slash::Fn(
									&FilePath.to_string_lossy(),
								)
							},
						}
					},

					Err(_) => {
						Hosted::Path::Slash::Fn(&FilePath.to_string_lossy())
					},
				}
			},

			_ => URI.path().trim_start_matches('/').to_string(),
		};

		match (IncludeWorkspaceFolder || Folders.len() > 1, &Info) {
			(true, Some((_, Name, _))) if !Name.is_empty() => {
				Ok(format!("{}/{}", Name, Relative))
			},

			_ => Ok(Relative),
		}
	}

	/// Reports whether `URI` is trusted. Trust is workspace-level, so this
	/// answers from the workspace trust state. For a non-`file` URI whose
	/// scheme has a registered canonical-URI provider, the canonical URI is
	/// requested through the provider first (workspace-trust canonicalization);
	/// the answer itself remains the workspace-level trust flag.
	async fn IsResourceTrusted(
		&self,

		URI:Url,
	) -> Result<bool, Error_Common::ErrorCommon> {
		let Canonical = self.CanonicalURIForTrust(&URI).await;

		if Canonical != URI {
			dev_log!(
				"workspaces",
				"[WorkspaceProvider] IsResourceTrusted canonical {} -> {}",
				URI,
				Canonical
			);
		}

		self.IsWorkSpaceTrusted().await
	}

	/// Searches file contents across the workspace by delegating to
	/// `Search::Trait::TextSearch`.
	async fn FindTextInFiles(
		&self,

		Query:Value,

		Options:Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		use Common::Search::WorkbenchSearch as _;

		self.TextSearch(Query, Options).await
	}

	/// Registers a recursive file-system watcher for the glob's base (or the
	/// first workspace folder) and returns its numeric handle.
	async fn CreateFileSystemWatcher(
		&self,

		GlobPattern:Value,

		IgnoreCreate:bool,

		IgnoreChange:bool,

		IgnoreDelete:bool,
	) -> Result<u32, Error_Common::ErrorCommon> {
		let Pattern = ExtractGlobPattern::Fn(&GlobPattern);

		let Root = match ExtractRelativeBase::Fn(&GlobPattern) {
			Some(Base) => PathBuf::from(Base),

			None => {
				self.ApplicationState
					.Workspace
					.GetWorkSpaceFolders()
					.first()
					.and_then(|Folder| Folder.URI.to_file_path().ok())
					.ok_or_else(|| {
						Error_Common::ErrorCommon::InvalidArgument {
							ArgumentName:"GlobPattern".into(),
							Reason:
								"CreateFileSystemWatcher requires a workspace \
					         folder or a RelativePattern base"
									.into(),
						}
					})?
			},
		};

		#[cfg(not(feature = "ReactorRegistry"))]
		let ID = self.ApplicationState.GetNextProviderHandle();

		#[cfg(feature = "ReactorRegistry")]
		let ID = self.ApplicationState.GetNextProviderHandle().await;

		self.RegisterFilteredWatcher(
			format!("workspace-watcher:{}", ID),

			Root,

			true,

			Pattern,

			crate::Environment::FileWatcherProvider::State::Filters::WatchFilter::FiltersWatchFilter {
			IgnoreChange,

			IgnoreCreate,

			IgnoreDelete,
		},
		)
		.await?;

		Ok(ID)
	}

	/// Registers a file-system provider for `Scheme` by delegating to the
	/// `FileSystem::Provider::Trait` implementation, which records the
	/// scheme → handle/capabilities entry in
	/// `Environment::FileSystemProvider::Registry`.
	async fn RegisterFileSystemProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		Common::FileSystem::Provider::ContractProviderTrait::RegisterFileSystemProvider(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
			Options,
		)
		.await
	}

	/// Replaces the `[Start, Start + DeleteCount)` folder range with `Added`
	/// and notifies the workspace delta.
	async fn UpdateWorkspaceFolders(
		&self,

		Start:u32,

		DeleteCount:u32,

		Added:Vec<Value>,
	) -> Result<bool, Error_Common::ErrorCommon> {
		let mut Folders =
			(&self.ApplicationState.Workspace).GetWorkSpaceFolders();

		let StartIndex = (Start as usize).min(Folders.len());

		let EndIndex =
			StartIndex.saturating_add(DeleteCount as usize).min(Folders.len());

		let mut ParsedAdded:Vec<WorkSpaceFolderStateDTO> = Vec::new();

		for Entry in &Added {
			let URIValue =
				Entry.get("uri").cloned().unwrap_or_else(|| Entry.clone());

			let URIString = match &URIValue {
				Value::String(Text) => Text.clone(),

				Value::Object(Object) => {
					Object
						.get("value")
						.or_else(|| Object.get("external"))
						.or_else(|| Object.get("path"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string()
				},

				_ => String::new(),
			};

			if URIString.is_empty() {
				continue;
			}

			let Ok(URI) = Url::parse(&URIString) else {
				continue;
			};

			let Name = Entry
				.get("name")
				.and_then(Value::as_str)
				.map(str::to_string)
				.unwrap_or_else(|| {
					URI.path()
						.trim_end_matches('/')
						.rsplit('/')
						.next()
						.unwrap_or("")
						.to_string()
				});

			if let Ok(Folder) = WorkSpaceFolderStateDTO::New(URI, Name, 0) {
				ParsedAdded.push(Folder);
			}
		}

		let Changed = DeleteCount > 0 || !ParsedAdded.is_empty();

		let AddedURIs:Vec<Url> =
			ParsedAdded.iter().map(|Folder| Folder.URI.clone()).collect();

		Folders.splice(StartIndex..EndIndex, ParsedAdded);

		for (Index, Folder) in Folders.iter_mut().enumerate() {
			Folder.Index = Index;
		}

		if Changed {
			#[cfg(not(feature = "ReactorWorkspaceState"))]
			crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify::Fn(
				&self.ApplicationState,

				Folders,
			);

			#[cfg(feature = "ReactorWorkspaceState")]
			crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify::Fn(
				&self.ApplicationState,

				Folders,
			)
			.await;
		}

		for FolderURI in &AddedURIs {
			self.AnnounceWorkspaceFolderIdentity(FolderURI).await;
		}

		Ok(Changed)
	}

	/// Opens a tunnel and records its descriptor in the service registry.
	async fn OpenTunnel(
		&self,

		Options:Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ID =
			format!("tunnel-{}", crate::MainThreadNext!(State.NextTunnelID));

		let mut Descriptor = match Options.clone() {
			Value::Object(Object) => Value::Object(Object),

			_ => json!({}),
		};

		if let Some(Object) = Descriptor.as_object_mut() {
			Object.insert("id".to_string(), json!(ID));

			Object.insert("options".to_string(), Options);
		}

		crate::MainThreadWrite!(State.Tunnels, Insert(ID, Descriptor.clone()));

		Ok(Descriptor)
	}

	/// Returns every open tunnel descriptor.
	async fn GetTunnels(&self) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		Ok(self.ApplicationState.Feature.MainThread.Services.Tunnels.Values())
	}

	/// Registers a text-document content provider for `Scheme` in the
	/// language-feature provider registry.
	async fn RegisterTextDocumentContentProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		let _ = self
			.RegisterProvider(
				SideCarIdentifier,
				ProviderType::DTOProviderType::TextDocumentContent,
				json!({ "scheme": Scheme }),
				json!({ "handle": ProviderHandle }),
				None,
			)
			.await?;

		Ok(())
	}

	/// Registers a task provider for `TaskType` in the task execution state.
	async fn RegisterTaskProvider(
		&self,

		TaskType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		let _ = SideCarIdentifier;

		#[cfg(not(feature = "ReactorTasks"))]
		self.ApplicationState
			.Feature
			.Tasks
			.RegisterProvider(ProviderHandle, &TaskType);

		#[cfg(feature = "ReactorTasks")]
		self.ApplicationState
			.Feature
			.Tasks
			.RegisterProvider(ProviderHandle, &TaskType)
			.await;

		Ok(())
	}

	/// Registers a notebook serializer in the notebook feature state.
	async fn RegisterNotebookSerializer(
		&self,

		NotebookType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Notebooks.Serializers,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"notebookType": NotebookType,
					"options": Options,
					"sidecar": SideCarIdentifier,
					"viewType": NotebookType,
				}),
			)
		);

		Ok(())
	}

	/// Registers a remote-authority resolver in the language-feature provider
	/// registry (authority prefix + handle record). Authority resolution itself
	/// stays with the stock workbench `$resolveAuthority` flow and the installed
	/// resolver extension, which the stock ext host answers over the native
	/// extension-host RPC; this record is the Mountain-side registration mirror.
	async fn RegisterRemoteAuthorityResolver(
		&self,

		AuthorityPrefix:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		let _ = self
			.RegisterProvider(
				SideCarIdentifier,
				ProviderType::DTOProviderType::RemoteAuthorityResolver,
				json!({ "authorityPrefix": AuthorityPrefix }),
				json!({ "handle": ProviderHandle }),
				None,
			)
			.await?;

		Ok(())
	}

	/// Registers a resource-label formatter.
	async fn RegisterResourceLabelFormatter(
		&self,

		FormatterID:String,

		Options:Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.ResourceLabelFormatters,
			Insert(
				FormatterID.clone(),
				json!({
					"formatterId": FormatterID,
					"options": Options,
				}),
			)
		);

		Ok(())
	}

	/// Registers a file-search provider for `Scheme`.
	async fn RegisterFileSearchProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.FileSearchProviders,
			Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a text-search provider for `Scheme`.
	async fn RegisterTextSearchProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.TextSearchProviders,
			Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers the tunnel provider: the `TunnelProvider` `provider` entry holds
	/// the provider handle and owning sidecar. Its presence is the one
	/// tunnel-provider activity fact (read by `AsExternalURI::Tunnel::TunnelProviderActive`
	/// and `TunnelProviderSideCar`); no separate `active` flag is written.
	async fn RegisterTunnelProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.TunnelProvider,
			Insert(
				"provider".to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a canonical-URI provider for `Scheme`.
	async fn RegisterCanonicalURIProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.CanonicalURIProviders,
			Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
					"state": "registered",
				}),
			)
		);

		Ok(())
	}

	/// Registers an edit-session identity provider for `Scheme`.
	async fn RegisterEditSessionIdentityProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.EditSessionIdentityProviders,
			Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
					"state": "registered",
				}),
			)
		);

		Ok(())
	}

	/// Registers a port-attributes provider.
	async fn RegisterPortAttributesProvider(
		&self,

		PortSelector:Value,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.PortsAttributesProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"portSelector": PortSelector,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a timeline provider for `Scheme`.
	async fn RegisterTimelineProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.TimelineProviders,
			Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a workspace timeline provider.
	async fn RegisterWorkspaceTimelineProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.WorkspaceTimelineProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers an AI text-search provider.
	async fn RegisterAITextSearchProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.AITextSearchProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Returns every open workspace folder as a typed
	/// `DTO::WorkspaceFolder`.
	async fn GetWorkSpaceFolders(
		&self,
	) -> Result<
		Vec<Common::Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder>,
		Error_Common::ErrorCommon,
	> {
		Ok(self
			.ApplicationState
			.Workspace
			.GetWorkSpaceFolders()
			.into_iter()
			.map(|Folder| {
				Common::Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder {
					Index:Folder.Index,

					Name:Folder.Name,

					URI:Folder.URI,
				}
			})
			.collect())
	}

	/// Resolves the typed workspace folder containing `URI`, or `None`.
	async fn ResolveWorkSpaceFolder(
		&self,

		URI:Url,
	) -> Result<
		Option<Common::Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder>,
		Error_Common::ErrorCommon,
	> {
		Ok(self.GetWorkSpaceFolderInfo(URI).await?.map(|(URI, Name, Index)| {
			Common::Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder {
				Index,
				Name,
				URI,
			}
		}))
	}

	/// Computes a line-level diff between the documents at `OriginalURI` and
	/// `ModifiedURI`.
	async fn GetTextDiff(
		&self,

		OriginalURI:Url,

		ModifiedURI:Url,

		Options:Option<
			Common::Workspace::DTO::TextDiff::TextDiffOptions::TextDiffTextDiffOptions,
		>,
	) -> Result<
		Common::Workspace::DTO::TextDiff::TextDiffResponse::TextDiffTextDiffResponse,
		Error_Common::ErrorCommon,
	> {
		let OriginalText = WorkspaceDocumentText(self, &OriginalURI).await?;

		let ModifiedText = WorkspaceDocumentText(self, &ModifiedURI).await?;

		let SplitLines = |Text:&str| -> Vec<String> {
			Text.split('\n')
				.map(|Line| Line.trim_end_matches('\r').to_string())
				.collect()
		};

		let IgnoreWhitespace = Options
			.as_ref()
			.and_then(|Each| Each.IgnoreTrimWhitespace)
			.unwrap_or(false);

		let (Changes, MayBeIncomplete) = TextDiffChanges(
			&SplitLines(&OriginalText),
			&SplitLines(&ModifiedText),
			IgnoreWhitespace,
		);

		Ok(Common::Workspace::DTO::TextDiff::TextDiffResponse::TextDiffTextDiffResponse {
			Changes,

			Complete:
				Common::Workspace::DTO::TextDiff::TextDiffComplete::TextDiffTextDiffComplete {
					Identical:OriginalText == ModifiedText,

					MayBeIncomplete,

					Moves:Vec::new(),
				},
		})
	}

	/// Returns the exec-server descriptor for `Authority`.
	///
	/// Local (empty) authorities answer `None`; a non-empty authority answers
	/// `Some` with `Available: false` because no remote exec server is
	/// registered in this environment.
	async fn GetRemoteExecServer(
		&self,

		Authority:String,
	) -> Result<
		Option<Common::Workspace::DTO::Folder::RemoteExecServer::FolderRemoteExecServer>,
		Error_Common::ErrorCommon,
	> {
		if Authority.trim().is_empty() {
			return Ok(None);
		}

		Ok(Some(Common::Workspace::DTO::Folder::RemoteExecServer::FolderRemoteExecServer {
			Authority,

			Available:false,

			Environment:None,
		}))
	}

	/// Decodes `Content` bytes into text using the requested encoding.
	async fn Decode(
		&self,

		Content:Value,

		Options:Option<Value>,
	) -> Result<String, Error_Common::ErrorCommon> {
		let Bytes = DecodeContentBytes(&Content);

		Ok(DecodeWithEncoding(
			&Bytes,
			Options
				.as_ref()
				.and_then(|Each| Each.get("encoding"))
				.and_then(Value::as_str),
		))
	}

	/// Encodes `Content` into a byte-array JSON value using the requested
	/// encoding.
	async fn Encode(
		&self,

		Content:String,

		Options:Option<Value>,
	) -> Result<Value, Error_Common::ErrorCommon> {
		let Encoding = Options
			.as_ref()
			.and_then(|Each| Each.get("encoding"))
			.and_then(Value::as_str)
			.map(str::to_ascii_lowercase);

		let Bytes:Vec<u8> = match Encoding.as_deref() {
			Some("utf16le") | Some("utf-16le") => {
				Content
					.encode_utf16()
					.flat_map(|Unit| Unit.to_le_bytes())
					.collect()
			},

			Some("latin1") | Some("iso8859-1") | Some("iso-8859-1") => {
				Content.chars().map(|Each| Each as u8).collect()
			},

			_ => Content.into_bytes(),
		};

		Ok(Value::Array(Bytes.into_iter().map(|Byte| json!(Byte)).collect()))
	}

	/// Finds files matching several glob patterns using `findFiles2` options.
	async fn FindFiles2(
		&self,

		Patterns:Vec<Value>,

		Options:Option<
			Common::Workspace::DTO::Search::FindFiles2Options::SearchFindFiles2Options,
		>,
	) -> Result<Vec<Url>, Error_Common::ErrorCommon> {
		let OptionsRef = Options.as_ref();

		let MaxResults = OptionsRef.and_then(|Each| Each.MaxResults);

		let UseIgnoreFiles = OptionsRef
			.and_then(|Each| Each.UseIgnoreFiles.as_ref())
			.and_then(Value::as_bool)
			.unwrap_or(true);

		let FollowSymlinks =
			OptionsRef.and_then(|Each| Each.FollowSymlinks).unwrap_or(false);

		let Exclude = OptionsRef
			.and_then(|Each| Each.Exclude.as_ref())
			.and_then(|List| List.first())
			.cloned();

		let mut Results:Vec<Url> = Vec::new();

		let mut Seen = BBTreeSet::new();

		for Pattern in Patterns {
			let PatternValue = match Pattern {
				Value::String(Text) => Value::String(Text),

				Other => {
					Other
						.get("pattern")
						.or_else(|| Other.get("value"))
						.cloned()
						.unwrap_or(Value::Null)
				},
			};

			if PatternValue.is_null() {
				continue;
			}

			let Found = self
				.FindFilesInWorkSpace(
					PatternValue,
					Exclude.clone(),
					MaxResults,
					UseIgnoreFiles,
					FollowSymlinks,
				)
				.await?;

			for URI in Found {
				if Seen.insert(URI.to_string()) {
					Results.push(URI);
				}
			}

			if let Some(Max) = MaxResults {
				if Results.len() >= Max {
					Results.truncate(Max);

					break;
				}
			}
		}

		Ok(Results)
	}

	/// Atomically applies a sequence of workspace edits, stopping at the first
	/// step that does not fully apply.
	async fn ApplyEditSequence(
		&self,

		Steps:Vec<
			Common::Workspace::DTO::Folder::WorkspaceEditUndoStep::FolderWorkspaceEditUndoStep,
		>,
	) -> Result<bool, Error_Common::ErrorCommon> {
		for Step in Steps {
			if !self
				.ApplyWorkSpaceEdit({
					let Eliminated:RuntimeDTO = serde_json::from_value(Step.Edit)?;

					Eliminated
				})
				.await?
			{
				return Ok(false);
			}
		}

		Ok(true)
	}

	/// Subscribes to `workspace.onWillSaveTextDocument`.
	async fn OnWillSaveTextDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onWillSaveTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onWillCreateFiles`.
	async fn OnWillCreateFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onWillCreateFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidCreateFiles`.
	async fn OnDidCreateFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidCreateFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onWillDeleteFiles`.
	async fn OnWillDeleteFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onWillDeleteFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidDeleteFiles`.
	async fn OnDidDeleteFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidDeleteFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onWillRenameFiles`.
	async fn OnWillRenameFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onWillRenameFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidRenameFiles`.
	async fn OnDidRenameFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidRenameFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidChangeWorkspaceFolders`.
	async fn OnDidChangeWorkspaceFolders(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidChangeWorkspaceFolders",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidGrantWorkspaceTrust`.
	async fn OnDidGrantWorkspaceTrust(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidGrantWorkspaceTrust",

			ListenerHandle,
		);

		Ok(())
	}

	/// Invokes the file-search provider registered for `Scheme`; `file` runs
	/// the local workspace walk, a non-`file` scheme forwards to the owning
	/// extension host and collects its streamed file matches.
	async fn InvokeFileSearchProvider(
		&self,

		Scheme:String,

		Query:Common::Workspace::DTO::Search::FileSearchQuery::SearchFileSearchQuery,

		Options:Common::Workspace::DTO::Search::FileSearchOptions::SearchFileSearchOptions,
	) -> Result<Vec<Url>, Error_Common::ErrorCommon> {
		if Scheme == "file" || Scheme.is_empty() {
			let Pattern = if !Query.Pattern.is_empty() {
				Query.Pattern
			} else {
				Options.Search.Includes.first().cloned().unwrap_or_default()
			};

			let Exclude =
				Options.Search.Excludes.first().map(|Pattern| json!(Pattern));

			return self
				.FindFilesInWorkSpace(
					json!(Pattern),
					Exclude,
					Options.MaxResults.map(|Max| Max as usize),
					Options.Search.UseIgnoreFiles,
					Options.Search.FollowSymlinks,
				)
				.await;
		}

		let (Handle, SideCar) = SearchRegistration(
			&self
				.ApplicationState
				.Feature
				.MainThread
				.Services
				.FileSearchProviders,
			&Scheme,
		)
		.ok_or_else(|| {
			Error_Common::ErrorCommon::FeatureNotAvailable {
				FeatureName:format!(
					"Workspace::InvokeFileSearchProvider('{}')",
					Scheme
				),
			}
		})?;

		let FolderQueries = SearchFolderQueries(self, &Options.Search, None);

		if FolderQueries.is_empty() {
			return Ok(Vec::new());
		}

		let IncludeMap = SearchGlobMap(&Options.Search.Includes);

		let ExcludeMap = SearchGlobMap(&Options.Search.Excludes);

		let mut RawQuery = json!({
			"filePattern": Query.Pattern,
			"folderQueries": FolderQueries,
			"type": 1,
		});

		if let Some(Object) = RawQuery.as_object_mut() {
			if let Some(MaxResults) = Options.MaxResults {
				Object.insert("maxResults".to_string(), json!(MaxResults));
			}

			if let Some(CacheKey) = SearchCacheKey(&Options.Session) {
				Object.insert("cacheKey".to_string(), json!(CacheKey));
			}

			if !IncludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true)
			{
				Object.insert("includePattern".to_string(), IncludeMap);
			}

			if !ExcludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true)
			{
				Object.insert("excludePattern".to_string(), ExcludeMap);
			}
		}

		let Session = OpenSearchInvocation(Handle);

		let _SessionGuard = SearchSessionGuard(Session);

		let Outcome = Vine::Client::Dispatch::SendRequest::Fn(
			&SideCar,
			"search.provideFileSearchResults".to_string(),
			json!({
				"handle": Handle,
				"query": RawQuery,
				"scheme": Scheme.clone(),
				"session": Session,
			}),
			SearchInvocationTimeoutMilliseconds,
		)
		.await;

		let Batches = SettleSearchInvocation(Session).await;

		match Outcome {
			Ok(_) => Ok(FileSearchURLs(&Batches)),

			Err(Error) => {
				Err(Error_Common::ErrorCommon::IPCError {
					Description:format!(
						"Workspace::InvokeFileSearchProvider('{}'): {}",
						Scheme, Error
					),
				})
			},
		}
	}

	/// Invokes the text-search provider registered for `Scheme`; `file` runs
	/// the local text search, a non-`file` scheme forwards to the owning
	/// extension host and collects its streamed text matches.
	async fn InvokeTextSearchProvider(
		&self,

		Scheme:String,

		Query:Common::Workspace::DTO::Search::TextSearchQuery::SearchTextSearchQuery,

		Options:Common::Workspace::DTO::Search::TextSearchOptions::SearchTextSearchOptions,
	) -> Result<Value, Error_Common::ErrorCommon> {
		if Scheme == "file" || Scheme.is_empty() {
			return Common::Search::WorkbenchSearch::TextSearch(
				self,
				json!({
					"is_case_sensitive": Query.IsCaseSensitive,
					"is_multiline": Query.IsMultiline,
					"is_reg_exp": Query.IsRegExp,
					"is_word_match": Query.IsWordMatch,
					"pattern": Query.Pattern,
				}),
				json!({
					"exclude": Options.Search.Excludes,
					"follow_symlinks": Options.Search.FollowSymlinks,
					"include": Options.Search.Includes,
					"max_file_size": Options.MaxFileSize,
					"max_results": Options.MaxResults as usize,
				}),
			)
			.await;
		}

		let (Handle, SideCar) = SearchRegistration(
			&self
				.ApplicationState
				.Feature
				.MainThread
				.Services
				.TextSearchProviders,
			&Scheme,
		)
		.ok_or_else(|| {
			Error_Common::ErrorCommon::FeatureNotAvailable {
				FeatureName:format!(
					"Workspace::InvokeTextSearchProvider('{}')",
					Scheme
				),
			}
		})?;

		let FolderQueries = SearchFolderQueries(
			self,
			&Options.Search,
			Options.Encoding.as_deref(),
		);

		if FolderQueries.is_empty() {
			return Ok(json!([]));
		}

		let IncludeMap = SearchGlobMap(&Options.Search.Includes);

		let ExcludeMap = SearchGlobMap(&Options.Search.Excludes);

		let mut RawQuery = json!({
			"contentPattern": {
				"isCaseSensitive": Query.IsCaseSensitive.unwrap_or(false),
				"isMultiline": Query.IsMultiline.unwrap_or(false),
				"isRegExp": Query.IsRegExp.unwrap_or(false),
				"isWordMatch": Query.IsWordMatch.unwrap_or(false),
				"pattern": Query.Pattern,
			},
			"folderQueries": FolderQueries,
			"maxResults": Options.MaxResults,
			"type": 2,
		});

		if let Some(Object) = RawQuery.as_object_mut() {
			if let Some(MaxFileSize) = Options.MaxFileSize {
				Object.insert("maxFileSize".to_string(), json!(MaxFileSize));
			}

			if let Some(Preview) = &Options.PreviewOptions {
				Object.insert(
					"previewOptions".to_string(),
					json!({
						"charsPerLine": Preview.CharsPerLine,
						"matchLines": Preview.MatchLines,
					}),
				);
			}

			if !IncludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true)
			{
				Object.insert("includePattern".to_string(), IncludeMap);
			}

			if !ExcludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true)
			{
				Object.insert("excludePattern".to_string(), ExcludeMap);
			}
		}

		let Session = OpenSearchInvocation(Handle);

		let _SessionGuard = SearchSessionGuard(Session);

		let Outcome = Vine::Client::Dispatch::SendRequest::Fn(
			&SideCar,
			"search.provideTextSearchResults".to_string(),
			json!({
				"handle": Handle,
				"query": RawQuery,
				"scheme": Scheme.clone(),
				"session": Session,
			}),
			SearchInvocationTimeoutMilliseconds,
		)
		.await;

		match Outcome {
			Ok(_) => {
				Ok(TextSearchMatches(SettleSearchInvocation(Session).await))
			},

			Err(Error) => {
				Err(Error_Common::ErrorCommon::IPCError {
					Description:format!(
						"Workspace::InvokeTextSearchProvider('{}'): {}",
						Scheme, Error
					),
				})
			},
		}
	}

	/// Subscribes to tunnel changes.
	async fn OnDidChangeTunnels(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidChangeTunnels",

			ListenerHandle,
		);

		Ok(())
	}
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	DTO::RuntimeDTO,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
	Workspace,
	Workspace::{EditApplier::WorkspaceEditApplier as _, Provider::WorkspaceProviderTrait as _},
};

use async_trait::async_trait;

use globset::GlobBuilder;

use ignore::WalkBuilder;

use serde_json::{Value, json};

use tokio::sync::Notify;

use url::Url;

use tauri::Emitter;

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::super::Cache::FindFilesCacheKey::CacheFindFilesCacheKey as FindFilesCacheKey;

use super::super::Cache::FindFilesCachePut::Fn as FindFilesCachePut;

use super::super::Cache::FindFilesCacheGet::Fn as FindFilesCacheGet;

use super::super::Search::Session::SearchInvocationTimeoutMilliseconds::Const as SearchInvocationTimeoutMilliseconds;

use super::super::Search::Session::OpenSearchInvocation::Fn as OpenSearchInvocation;

use super::super::Search::Session::SearchSessionGuard::SessionSearchSessionGuard as SearchSessionGuard;

use super::super::Search::Session::SettleSearchInvocation::Fn as SettleSearchInvocation;

use super::super::Search::Queries::SearchGlobMap::Fn as SearchGlobMap;

use super::super::Search::Queries::SearchFolderQueries::Fn as SearchFolderQueries;

use super::super::Search::Queries::SearchCacheKey::Fn as SearchCacheKey;

use super::super::Search::Queries::FileSearchURLs::Fn as FileSearchURLs;

use super::super::Search::Queries::TextSearchMatches::Fn as TextSearchMatches;

use super::super::Registration::SearchRegistration::Fn as SearchRegistration;

use super::super::Registration::URIStartsWithFolder::Fn as URIStartsWithFolder;

use super::super::Cache::FindFilesInFlight::Fn as FindFilesInFlight;

use super::super::Trust::LoadPersistedWorkspaceTrust::Fn as LoadPersistedWorkspaceTrust;

use super::super::Trust::PersistWorkspaceTrust::Fn as PersistWorkspaceTrust;

use super::super::Documents::WorkspaceDocumentText::Fn as WorkspaceDocumentText;

use super::super::Documents::TextDiffChanges::Fn as TextDiffChanges;

use super::super::Documents::DecodeContentBytes::Fn as DecodeContentBytes;

use super::super::Documents::DecodeWithEncoding::Fn as DecodeWithEncoding;

use bbtree::unsync::BBTreeSet;

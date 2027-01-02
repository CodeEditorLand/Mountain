//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Routing::route::Fn: routes extensions commands

/// Routes extensions commands. Returns Some(result) for handled commands,
/// None otherwise (caller falls through to next dispatch arm).
pub(crate) async fn Fn(
	ApplicationHandle: tauri::AppHandle,

	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			Store::Foundation::Vocabulary::IPC::Extensions::Get_All::Const => Some(ExtensionsGetAll(RunTime.clone()).await),

			Store::Foundation::Vocabulary::IPC::Extensions::Get::Const => {
				Some(ExtensionsGet(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Is_Active::Const => {
				Some(ExtensionsIsActive(RunTime.clone(), Arguments).await)
			},

			// `extensions:activate(extensionID)` - prefer the exact
			// `$activate(id, reason)` request so only this extension (and its
			// dependencies) is activated; fall back to `$activateByEvent` for
			// the extension's declared events (or `*` when none) only when the
			// exact request fails, so unrelated extensions sharing an event are
			// not activated in the normal path.
			Store::Foundation::Vocabulary::IPC::Extensions::Activate::Const => {
				let ExtensionID = ArgString(&Arguments, 0);

				dev_log!("extensions", "extensions:activate id={}", ExtensionID);

				if ExtensionID.is_empty() {
					Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")))
				} else if crate::ExtensionManagement::Enablement::Query::IsDisabled::Fn(
					&RunTime.Environment,
					&ExtensionID,
				) {
					dev_log!(
						"extensions",

						"extensions:activate refused (disabled): {}",

						ExtensionID
					);

					Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")))
				} else {
					// Exact activation first: `ActivateExtension` sends
					// `$activate` with the real extension id and records
					// Registered -> Activating -> Activated/Failed.
					let Exact = RunTime
						.Environment
						.ActivateExtension(ExtensionID.clone())
						.await;

					if let Err(Error) = Exact {
						dev_log!(
							"extensions",

							"extensions:activate {} -> $activate failed ({}); \
							 falling back to $activateByEvent",

							ExtensionID,

							Error
						);

						let Scanned = &RunTime
							.Environment
							.ApplicationState
							.Extension
							.ScannedExtensions;

						let Declared = match Scanned.Get(&ExtensionID) {
							Some(Description) => Description.ActivationEvents,

							None => Scanned
								.GetAll()
								.into_iter()
								.find(|(Key, _)| {
									Key.eq_ignore_ascii_case(&ExtensionID)
								})
								.and_then(|(_, Description)| {
									Description.ActivationEvents
								}),
						};

						let mut Events:Vec<String> = match Declared {
							Some(List) => List
								.into_iter()
								.filter(|Event| !Event.trim().is_empty())
								.collect(),

							None => Vec::new(),
						};

						let SynthesizedWildcard = Events.is_empty();

						if SynthesizedWildcard {
							Events.push("*".to_string());
						}

						let mut DeliveredEvents:Vec<String> = Vec::new();

						let mut Fallback_Failures:Vec<String> = Vec::new();

						for Event in Events {
							dev_log!(
								"extensions",

								"extensions:activate {} -> $activateByEvent({})",

								ExtensionID,

								Event
							);

							// `$activateByEvent` is a request route in Cocoon
							// (`ReverseRequests`), not a notification, so the
							// fallback must use SendRequest; a notification would
							// be rejected as UnmappedNotification.
							match Vine::Client::Dispatch::SendRequest::Fn(
								"cocoon-main",

								"$activateByEvent".to_string(),

								json!({ "activationEvent": Event.clone() }),

								30_000,
							)
							.await
							{
								Ok(_) => DeliveredEvents.push(Event),

								Err(Error) => {
									dev_log!(
										"extensions",

										"warn: extensions:activate {} fallback \
										 $activateByEvent({}) failed: {}",
										ExtensionID,

										Event,

										Error
									);

									Fallback_Failures
										.push(format!("{Event}: {Error}"));
								},
							}
						}

						// The failure is not swallowed: an exact `$activate`
						// rejection is only recovered when the declared-event
						// fallback delivered at least one event for a known
						// extension. A wildcard-only fallback (unknown extension or
						// no declared events) cannot confirm this extension, and a
						// fallback with no delivered event failed outright.
						if SynthesizedWildcard || DeliveredEvents.is_empty() {
							let Details = match SynthesizedWildcard {
								true => String::from(
									"; only the synthesized `*` activation event \
									 was delivered, so the requested extension's \
									 activation is unconfirmed",
								),

								false => match Fallback_Failures.last() {
									Some(Last) => {
										format!(
											"; $activateByEvent fallback failed: \
											 {Last}"
										)
									},

									None => String::from(
										"; $activateByEvent fallback delivered no \
										 activation event",
									),
								},
							};

							return Some(Err(format!(
								"extensions:activate {ExtensionID}: $activate failed: \
								 {Error}{Details}"
							)));
						}

						if !DeliveredEvents.is_empty() && !SynthesizedWildcard {
							let FirstEvent = DeliveredEvents
								.first()
								.cloned()
								.unwrap_or_else(|| "*".to_string());

							let Registry = &RunTime
								.Environment
								.ApplicationState
								.Feature
								.MainThread
								.Services
								.Extensions;

							if !Registry.Contains(&ExtensionID) {
								crate::MainThreadWrite!(Registry, Insert(
									ExtensionID.clone(),

									json!({
										"extensionId": ExtensionID.clone(),
										"state": "registered",
									}),
								));
							}

							// The reactor command closure owns its captures, so
							// the key borrow must not alias the moved identifier.
							let Key = ExtensionID.clone();

							crate::MainThreadWrite!(Registry, UpdateEntry(&Key, move |Extension| {
								Extension.insert(
									"active".to_string(),

									json!(false),
								);

								Extension.insert(
									"state".to_string(),

									json!("activating"),
								);

								Extension.insert(
									"reason".to_string(),

									json!({
										"startup": false,
										"extensionId": {
											"value": ExtensionID.clone(),
										},
										"activationEvent": FirstEvent,
									}),
								);

								Extension.insert(
									"fallbackActivationEvents".to_string(),

									json!(DeliveredEvents),
								);

								Extension.remove("error");

								Extension.remove("failedAt");

								Extension.remove("missingExtensionDependency");
							}));
						}
					} else {
						dev_log!(
							"extensions",

							"extensions:activate {} -> $activate ok",

							ExtensionID
						);
					}

					Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")))
				}
			},

			// `ExtensionManagementChannelClient.getInstalled` →
			// `extensions:getInstalled`. `ExtensionsGetInstalled` builds the
			// `ILocalExtension[]` wrapper; `ExtensionsGetAll` returns raw
			// manifests. Do NOT alias - payload shapes differ.
			Store::Foundation::Vocabulary::IPC::Extensions::Get_Installed::Const | Store::Foundation::Vocabulary::IPC::Extensions::Scan_System_Extensions::Const => {
				// Log a bounded preview of every argument; `Arguments[0]` is the
				// type filter.
				let ArgsSummary = Arguments
					.iter()
					.enumerate()
					.map(|(Index, V)| {
						let Preview = M!(serde_json::to_string(V) |> Default);

						let Trimmed = if Preview.len() > 180 {
							let CutAt = Preview
								.char_indices()
								.map(|(Index, _)| Index)
								.take_while(|Index| *Index <= 180)
								.last()
								.unwrap_or(0);

							format!("{}...", &Preview[..CutAt])
						} else {
							Preview
						};

						format!("[{}]={}", Index, Trimmed)
					})
					.collect::<Vec<_>>()
					.join(" ");

				dev_log!("extensions", "{} Arguments={}", command, ArgsSummary);

				// `scanSystemExtensions` →
				// `getInstalled(type=ExtensionType.System)`.
				let EffectiveArgs =
					if *command == *Store::Foundation::Vocabulary::IPC::Extensions::Scan_System_Extensions::Const {
						let mut Overridden = Arguments.clone();

						if Overridden.is_empty() {
							Overridden.push(Value::Null);
						}

						Overridden[0] = json!(0);

						Overridden
					} else {
						Arguments.clone()
					};

				Some(
					ExtensionsGetInstalled(RunTime.clone(), EffectiveArgs)
						.await
						.map(super::super::Envelope::Overlay_Metadata::Fn),
				)
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Scan_User_Extensions::Const => {
				dev_log!(
					"extensions",

					"{} (forwarded to getInstalled with type=User)",

					command
				);

				let mut UserArgs = Arguments.clone();

				if UserArgs.is_empty() {
					UserArgs.push(Value::Null);
				}

				UserArgs[0] = json!(1);

				Some(
					ExtensionsGetInstalled(RunTime.clone(), UserArgs)
						.await
						.map(super::super::Envelope::Overlay_Metadata::Fn),
				)
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Get_Uninstalled::Const => {
				dev_log!(
					"extensions",

					"{} (refused: no uninstalled-extension record)",

					command
				);

				Some(Err(String::from(
					"extensions:getUninstalled is not supported by this host: semantics of the legacy channel is a cross-profile uninstalled registry, and no profile or uninstalled-extension record is modelled (uninstall drops the scanner entry and the metadata record)",
				)))
			},

			// Gallery queries: one registry entry per named identifier.
			Store::Foundation::Vocabulary::IPC::Extensions::Query::Const
			| Store::Foundation::Vocabulary::IPC::Extensions::Get_Extensions::Const => {
				let IDs = super::super::Identity::IDs_From_Args::Fn(&Arguments);

				let TargetPlatform = Arguments
					.get(1)
					.and_then(Value::as_object)
					.and_then(|Options| Options.get("targetPlatform"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Options =
					crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::From_Args(
						&Arguments,
					);

				let RequestedVersion = Arguments
					.get(1)
					.and_then(Value::as_object)
					.and_then(|Options| Options.get("version"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				dev_log!(
					"extensions",

					"{} querying {} identifier(s) (targetPlatform={})",

					command,

					IDs.len(),

					match TargetPlatform.is_empty() {
						true => "host",

						false => TargetPlatform.as_str(),
					}
				);

				let Outcome = match IDs.len() > 1 {
					true => {
						crate::ExtensionManagement::Gallery::API::Query::Query_Latest_Options::Fn(
							&IDs,

							&TargetPlatform,

							&Options,
						)
						.await
					},

					false => {
						crate::ExtensionManagement::Gallery::API::Query::Query_With_Options::Fn(
							&IDs,

							&RequestedVersion,

							&TargetPlatform,

							&Options,
						)
						.await
					},
				};

				match Outcome {
					Ok(Entries) => Some(Ok(Value::Array(Entries))),

					Err(Why) => Some(Err(Why)),
				}
			},

			// The registry publishes no recommendation feed; refuse explicitly
			// instead of answering an empty list that looks like "no
			// recommendations".
			Store::Foundation::Vocabulary::IPC::Extensions::Get_Recommendations::Const => {
				dev_log!(
					"extensions",

					"{} (product-configured recommendations)",

					command
				);

				Some(crate::ExtensionManagement::ProductRecommendations::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Search::Const => {
				let (
					Query,

					Size,

					Offset,

					SortBy,

					SortOrder,

					Category,

					TargetPlatform,
				) = super::super::Query::Search_Arguments::Fn(&Arguments);

				let Options =
					crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::From_Args(
						&Arguments,
					);

				dev_log!(
					"extensions",

					"extensions:search query='{}' size={} offset={} \
					 sortBy='{}' sortOrder='{}' category='{}' \
					 targetPlatform='{}'",

					Query,

					Size,

					Offset,

					SortBy,

					SortOrder,

					Category,

					TargetPlatform
				);

				match crate::ExtensionManagement::Gallery::API::Search::Search_With_Options::Fn(
					&Query,

					Offset,

					Size,

					&SortBy,

					&SortOrder,

					&Category,

					&TargetPlatform,

					&Options,
				)
				.await
				{
					Ok(Result) => Some(Ok(Result)),

					Err(Why) => Some(Err(Why)),
				}
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Get_Core_Translation::Const => {
				let Extension = Arguments.first().cloned().unwrap_or(Value::Null);

				let Identifier =
					super::super::Identity::ID_From_Value::Fn(&Extension)
						.unwrap_or_default();

				if Identifier.is_empty() {
					return Some(Err(String::from(
						"extensions:getCoreTranslation requires an extension \
						 identifier",
					)));
				}

				let Language = Arguments
					.get(1)
					.and_then(Value::as_str)
					.unwrap_or("")
					.trim()
					.to_string();

				if Language.is_empty() {
					return Some(Err(String::from(
						"extensions:getCoreTranslation requires a language id \
						 in argument 1",
					)));
				}

				let Version = Extension
					.get("version")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let TargetPlatform = Extension
					.get("properties")
					.and_then(|Properties| {
						Properties.get("targetPlatform")
					})
					.or_else(|| Extension.get("targetPlatform"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Options =
					crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::From_Args(
						&Arguments,
					);

				dev_log!(
					"extensions",

					"extensions:getCoreTranslation {} locale={}",

					Identifier,

					Language
				);

				match crate::ExtensionManagement::Gallery::API::Translation::CoreTranslation::Fn(
					&Identifier,

					&Version,

					&TargetPlatform,

					&Language,

					&Options,
				)
				.await
				{
					Ok(Some(Body)) => Some(Ok(Body)),

					Ok(None) => Some(Ok(Value::Null)),

					Err(Why) => Some(Err(Why)),
				}
			},

			// The workbench bridge forwards every write to VS Code's
			// disabled-extension list here so Mountain can keep the extension
			// host in step with the UI.
			Store::Foundation::Vocabulary::IPC::Extensions::Set_Disabled::Const => {
				let IDs = crate::ExtensionManagement::Enablement::Query::Parse::Fn(
					Arguments.first().unwrap_or(&Value::Null),
				);

				// Optional second argument: the workbench storage scope
				// (`StorageScope.WORKSPACE = 1`) or its name. The Rest bridge
				// forwards `[value, scope]`, so a workspace-scoped write targets
				// the workspace memento instead of overwriting the global list.
				let Workspace = super::super::Identity::Scope_Is_Workspace::Fn(Arguments.get(1));

				dev_log!(
					"extensions",

					"extensions:setDisabled count={} workspace={}",

					IDs.len(),

					Workspace
				);

				crate::ExtensionManagement::Enablement::Persist::SetDisabledScoped::Fn(
					&RunTime.Environment,

					&IDs,

					Workspace,
				)
				.await;

				crate::ExtensionManagement::Enablement::Delta::Sync::Fn(&RunTime.Environment);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")))
			},

			// Mirror write for VS Code's `extensionsIdentifiers/enabled`
			// override list. The workbench writes a workspace re-enable here;
			// Mountain subtracts the stored ids from the effective disabled set
			// and pushes the delta to Cocoon.
			"extensions:setEnabled" | "extensions:updateEnabled" => {
				let IDs = crate::ExtensionManagement::Enablement::Query::Parse::Fn(
					Arguments.first().unwrap_or(&Value::Null),
				);

				let Workspace = super::super::Identity::Scope_Is_Workspace::Fn(Arguments.get(1));

				dev_log!(
					"extensions",

					"extensions:setEnabled count={} workspace={}",

					IDs.len(),

					Workspace
				);

				crate::ExtensionManagement::Enablement::Persist::SetEnabledScoped::Fn(
					&RunTime.Environment,

					&IDs,

					Workspace,
				)
				.await;

				crate::ExtensionManagement::Enablement::Delta::Sync::Fn(&RunTime.Environment);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")))
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Download::Const => {
				let Identifier = Arguments
					.first()
					.and_then(super::super::Identity::ID_From_Value::Fn)
					.unwrap_or_default();

				if Identifier.is_empty() {
					return Some(Err(String::from(
						"extensions:download requires an extension identifier",
					)));
				}

				let Version = super::super::Identity::Version_From_Args::Fn(&Arguments);

				let TargetPlatform = Arguments
					.first()
					.and_then(|Each| {
						Each.get("properties")
							.and_then(|Properties| {
								Properties.get("targetPlatform")
							})
							.or_else(|| Each.get("targetPlatform"))
					})
					.and_then(Value::as_str)
					.or_else(|| {
						Arguments.get(2).and_then(Value::as_str)
					})
					.unwrap_or("")
					.to_string();

				let mut Options =
					crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::From_Args(
						&Arguments,
					);

				// The workbench's `download(extension, operation,
				// donotVerifySignature)` passes the skip flag as a bare third
				// boolean; the gallery substitute passes the target platform
				// there instead. A true boolean in a later slot turns signature
				// verification off.
				if Arguments
					.iter()
					.skip(2)
					.filter_map(Value::as_bool)
					.any(|Skip| Skip)

				{
					Options.VerifySignature = false;
				}

				dev_log!(
					"extensions",

					"extensions:download {} @ {} (targetPlatform={})",

					Identifier,

					match Version.is_empty() {
						true => "latest",

						false => Version.as_str(),
					},

					match TargetPlatform.is_empty() {
						true => "host",

						false => TargetPlatform.as_str(),
					},
				);

				// Opt-in `ReactorExtensionState` + `LAND_EXTENSION_INSTALL_PROACTOR`:
				// single-flight the gallery download through the bounded
				// proactor; otherwise keep the direct download unchanged.
				#[cfg(feature = "ReactorExtensionState")]
				let Downloaded =
					if crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Bridge::Enabled()

					{
						crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Bridge::Download(
							&Identifier,

							&Version,

							&TargetPlatform,

							&Options,
						)
						.await
					} else {
						crate::ExtensionManagement::Gallery::API::Download::Download_With_Options::Fn(
							&Identifier,

							&Version,

							&TargetPlatform,

							&Options,
						)
						.await
					};

				#[cfg(not(feature = "ReactorExtensionState"))]
				let Downloaded =
					crate::ExtensionManagement::Gallery::API::Download::Download_With_Options::Fn(
						&Identifier,

						&Version,

						&TargetPlatform,

						&Options,
					)
					.await;

				match Downloaded {
					Ok(URI) => Some(Ok(URI)),

					Err(Why) => {
						dev_log!(
							"extensions",

							"extensions:download {} @ {} failed: {}",

							Identifier,

							match Version.is_empty() {
								true => "latest",

								false => Version.as_str(),
							},

							Why
						);

						Some(Err(Why))
					},
				}
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Get_Extensions_Control_Manifest::Const => {
				dev_log!("extensions", "{} (control manifest)", command);

				Some(Ok(
					crate::ExtensionManagement::Gallery::API::Manifest::ControlManifest::Fn(),
				))
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Reset_Pinned_State_For_All_User_Extensions::Const => {
				let Pinned = Arguments
					.first()
					.and_then(Value::as_bool)
					.unwrap_or(false);

				let mut Fields = serde_json::Map::new();

				Fields.insert("pinned".to_string(), Value::Bool(Pinned));

				let Scanned = &RunTime
					.Environment
					.ApplicationState
					.Extension
					.ScannedExtensions;

				let mut Updated = 0usize;

				for (Key, Description) in Scanned.GetAll() {
					if Description.IsBuiltin {
						continue;
					}

					let ID = Description
						.Identifier
						.get("value")
						.and_then(Value::as_str)
						.filter(|Each| !Each.is_empty())
						.map(str::to_string)
						.unwrap_or(Key);

					#[cfg(not(feature = "ReactorExtensionMetadata"))]
					// swallow-policy: justified: metadata merge returns the merged object; not a failure (errors are logged by the owner)
					let _ = ExtensionMetadata::Merge::Fn(&ID.to_lowercase(), &Fields);

					#[cfg(feature = "ReactorExtensionMetadata")]
					// swallow-policy: justified: metadata merge returns the merged object; not a failure (errors are logged by the owner)
					let _ = ExtensionMetadata::Merge::Fn(&ID.to_lowercase(), &Fields).await;

					// swallow-policy: justified: metadata merge returns the merged object; not a failure (errors are logged by the owner)
					let _ = crate::ExtensionManagement::Enablement::Metadata::Record::Merge::Fn(
						&ID.to_lowercase(),

						&Fields,
					);

					Updated += 1;
				}

				crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration::Fn();

				dev_log!(
					"extensions",

					"{} set pinned={} on {} user extension(s)",

					command,

					Pinned,

					Updated
				);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")))
			},

			// Local VSIX install.
			Store::Foundation::Vocabulary::IPC::Extensions::Install::Const => {
				Some(
					ExtensionInstall::Fn::Fn(
						ApplicationHandle.clone(),

						RunTime.clone(),

						Arguments,
					)
					.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Extensions::Uninstall::Const => {
				Some(
					ExtensionUninstall::Fn(
						ApplicationHandle.clone(),

						RunTime.clone(),

						Arguments,
					)
					.await,
				)
			},

			// Reads `extension/package.json` from a `.vsix` archive.
			Store::Foundation::Vocabulary::IPC::Extensions::Get_Manifest::Const => {
				Some(ExtensionGetManifest::Fn(Arguments).await)
			},

			// `extensions:reinstall`: fetch the latest VSIX from the gallery
			// and install it through the same local-VSIX path.
			Store::Foundation::Vocabulary::IPC::Extensions::Reinstall::Const => {
				let ExtID = ArgString(&Arguments, 0);

				if ExtID.is_empty() {
					return Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")));
				}

				dev_log!(
					"extensions",

					"extensions:reinstall {} via gallery",

					ExtID
				);

				#[cfg(feature = "ReactorExtensionState")]
				let Reinstall_Download =
					if crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Bridge::Enabled()

					{
						crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Bridge::Download(
							&ExtID,

							"",

							"",

							&crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::default(),
						)
						.await
					} else {
						crate::ExtensionManagement::Gallery::API::Download::Download::Fn(&ExtID, "")
							.await
					};

				#[cfg(not(feature = "ReactorExtensionState"))]
				let Reinstall_Download =
					crate::ExtensionManagement::Gallery::API::Download::Download::Fn(&ExtID, "").await;

				match Reinstall_Download {
					Ok(URI) => {
						let mut InstallArgs:Vec<Value> = vec![URI];

						if let Some(Options) = Arguments
							.get(1)
							.filter(|Each| Each.is_object())

						{
							InstallArgs.push(Options.clone());
						}

						Some(
							ExtensionInstall::Fn::Fn(
								ApplicationHandle.clone(),

								RunTime.clone(),

								InstallArgs,
							)
							.await,
						)
					},

					Err(Why) => Some(Err(Why)),
				}
			},

			// `extensions:updateMetadata(local, metadata, profileLocation)`
			// asks the host to store `ILocalExtension` metadata (pinned,
			// preRelease, publisherId, uuid, ...) and answer the updated
			// extension. `Arguments[0]` is the local envelope (or its id) and
			// `Arguments[1]` the metadata object; merge it into the
			// process-local metadata store and answer the envelope overlaid
			// with the stored metadata. Only malformed arguments refuse.
			Store::Foundation::Vocabulary::IPC::Extensions::Update_Metadata::Const => {
				let LocalID = Arguments
					.first()
					.and_then(super::super::Identity::ID_From_Value::Fn)
					.unwrap_or_default();

				let Metadata = Arguments
					.get(1)
					.and_then(Value::as_object)
					.or_else(|| {
						Arguments
							.first()
							.and_then(|Local| Local.get("metadata"))
							.and_then(Value::as_object)
					})
					.cloned();

				let Some(mut Metadata) = Metadata else {
					dev_log!(
						"extensions",

						"{} refused: metadata argument is not an object (id={})",

						command,

						LocalID
					);

					return Some(Err(format!(
						"extensions:updateMetadata: expected a metadata object in \
						 argument 1 (id={LocalID})"
					)));
				};

				if LocalID.is_empty() {
					dev_log!(
						"extensions",

						"{} refused: missing extension identifier",

						command
					);

					return Some(Err(
						"extensions:updateMetadata: missing extension identifier \
						 in argument 0"
							.to_string(),
					));
				}

				// `Arguments[2]` is the profile location the metadata belongs
				// to. The metadata store is keyed by extension id only, so the
				// location is retained on the entry for callers that need the
				// per-profile association.
				if !Metadata.contains_key("profileLocation") {
					if let Some(Profile) =
						Arguments.get(2).filter(|Each| !Each.is_null())

					{
						Metadata.insert(
							"profileLocation".to_string(),

							Profile.clone(),
						);
					}
				}

				#[cfg(not(feature = "ReactorExtensionMetadata"))]
				let Merged = ExtensionMetadata::Merge::Fn(
					&LocalID.to_lowercase(),

					&Metadata,
				);

				#[cfg(feature = "ReactorExtensionMetadata")]
				let Merged = ExtensionMetadata::Merge::Fn(
					&LocalID.to_lowercase(),

					&Metadata,
				)
				.await;

				// Persist the same fields so pinned/preRelease/scopes survive a
				// host restart and a rescan. A third argument (or an embedded
				// `profileLocation`) additionally stores a profile-scoped copy
				// keyed `<id>@<location>` beside the base entry, so a later
				// overlay for that profile selects the profile's flags.
				let ProfileLocation = Arguments
					.get(2)
					.filter(|Each| !Each.is_null())
					.or_else(|| Metadata.get("profileLocation"))
					.map(|Each| match Each {
						Value::String(Text) => Text.clone(),

						Other => Other.to_string(),
					});

				// swallow-policy: justified: metadata merge returns the merged object; not a failure (errors are logged by the owner)
				let _ = crate::ExtensionManagement::Enablement::Metadata::Record::Merge_Profile::Fn(
					&LocalID.to_lowercase(),

					&Metadata,

					ProfileLocation.as_deref(),
				);

				crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration::Fn();

				dev_log!(
					"extensions",

					"{} stored {} metadata field(s) for {}",

					command,

					Metadata.len(),

					LocalID
				);

				// Answer the local envelope the caller sent, overlaid with the
				// complete stored metadata; a bare id answers with the merged
				// object.
				let Answer = match Arguments.first() {
					Some(Value::Object(Local)) => {
						let mut Updated = Local.clone();

						if let Value::Object(Stored) = &Merged {
							for (Key, Each) in Stored {
								Updated.insert(Key.clone(), Each.clone());
							}
						}

						Value::Object(Updated)
					},

					_ => Merged,
				};

				Some(Ok(Answer))
			},

			// Extension-management channels the workbench's channel client
			// calls that are not in the channel registry: platform, gallery
			// installs, zip, scope toggle and cache cleanup.
			"extensions:getTargetPlatform" => Some(Ok(json!(super::super::Query::Platform_Target::Fn()))),

			"extensions:installFromGallery" => {
				let Extension = Arguments.first().cloned().unwrap_or(Value::Null);

				let Options = Arguments.get(1).cloned().unwrap_or(Value::Null);

				dev_log!(
					"extensions",

					"extensions:installFromGallery {}",

					super::super::Identity::ID_From_Value::Fn(&Extension).unwrap_or_default()
				);

				match super::super::Envelope::Install_From_Gallery::Fn(&Extension, &Options, &ApplicationHandle, &RunTime).await {
					Ok(Local) => Some(Ok(Local)),

					Err(Why) => {
						dev_log!(
							"extensions",

							"extensions:installFromGallery failed: {}",

							Why
						);

						Some(Err(Why))
					},
				}
			},

			"extensions:installGalleryExtensions" => {
				let Items:Vec<Value> = Arguments
					.first()
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Results:Vec<Value> = Vec::new();

				for Item in Items {
					let Extension = Item
						.get("extension")
						.cloned()
						.unwrap_or_else(|| Item.clone());

					let Identifier = super::super::Identity::ID_From_Value::Fn(&Extension).unwrap_or_default();

					let Options =
						Item.get("options").cloned().unwrap_or(Value::Null);

					let Operation = Install_Options::Operation(Some(&Options));

					let ProfileLocation = Options
						.get("profileLocation")
						.cloned()
						.unwrap_or(Value::Null);

					match super::super::Envelope::Install_From_Gallery::Fn(&Extension, &Options, &ApplicationHandle, &RunTime).await {
						Ok(Local) => Results.push(json!({
							"identifier": { "id": Identifier },
							"operation": Operation,
							"profileLocation": ProfileLocation,
							"source": Extension,
							"local": Local,
						})),

						Err(Why) => {
							dev_log!(
								"extensions",

								"extensions:installGalleryExtensions failed for {}: {}",

								Identifier,

								Why
							);

							// The workbench channel carries JSON, so a bare
							// string would reach `toExtensionManagementError`
							// without a `.message` and the prompt would log
							// `undefined`. Keep the message in an Error-shaped
							// object the workbench can wrap and display.
							Results.push(json!({
								"identifier": { "id": Identifier },
								"operation": Operation,
								"profileLocation": ProfileLocation,
								"source": Extension,
								"error": {
									"name": "ExtensionManagementError",
									"message": Why,
								},
							}));
						},
					}
				}

				Some(Ok(Value::Array(Results)))
			},

			"extensions:uninstallExtensions" => {
				let Items:Vec<Value> = Arguments
					.first()
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Failed:Option<String> = None;

				for Item in Items {
					let Extension = Item
						.get("extension")
						.cloned()
						.unwrap_or_else(|| Item.clone());

					// Forward the item's options (profileLocation) so the
					// `sky://extensions/uninstalled` event carries the same
					// profile the workbench's channel client filters on.
					let Options = Item.get("options").cloned().unwrap_or(Value::Null);

					if let Some(Identifier) = super::super::Identity::ID_From_Value::Fn(&Extension) {
						if let Err(Why) = ExtensionUninstall::Fn(
							ApplicationHandle.clone(),

							RunTime.clone(),

							vec![json!(Identifier), Options],
						)
						.await
						{
							Failed = Some(Why);
						}
					}
				}

				match Failed {
					Some(Why) => Some(Err(Why)),

					None => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter"))),
				}
			},

			// Toggle `isApplicationScoped` on the local envelope and remember it
			// in the metadata store so the next `getInstalled` overlays it.
			// Built-ins and language packs are always application-scoped and
			// are returned unchanged.
			"extensions:toggleApplicationScope" => {
				let Local = Arguments.first().cloned().unwrap_or(Value::Null);

				match Local {
					Value::Object(mut Fields) => {
						let IsBuiltin = Fields
							.get("isBuiltin")
							.and_then(Value::as_bool)
							.unwrap_or(false);

						let IsLanguagePack = Fields
							.get("manifest")
							.and_then(|Manifest| Manifest.get("contributes"))
							.and_then(|Contributes| {
								Contributes.get("localizations")
							})
							.and_then(Value::as_array)
							.is_some_and(|Localizations| {
								!Localizations.is_empty()
							});

						if IsBuiltin || IsLanguagePack {
							return Some(Ok(Value::Object(Fields)));
						}

						let Current = Fields
							.get("isApplicationScoped")
							.and_then(Value::as_bool)
							.unwrap_or(false);

						let Toggled = !Current;

						Fields.insert(
							"isApplicationScoped".to_string(),

							Value::Bool(Toggled),
						);

						// Capture the envelope's location and version before
						// `Fields` moves into the updated envelope; the profile
						// membership write below records them in the profile's
						// `extensions.json`.
						let ProfileEntryLocation = Fields.get("location").cloned();

						let ProfileEntryVersion = Fields
							.get("manifest")
							.and_then(|Manifest| Manifest.get("version"))
							.and_then(Value::as_str)
							.unwrap_or("0.0.0")
							.to_string();

						let Updated = Value::Object(Fields);

						if let Some(ID) = super::super::Identity::ID_From_Value::Fn(&Updated) {
							let mut Metadata = serde_json::Map::new();

							Metadata.insert(
								"isApplicationScoped".to_string(),

								Value::Bool(Toggled),
							);

							#[cfg(not(feature = "ReactorExtensionMetadata"))]
							// swallow-policy: justified: metadata merge returns the merged object; not a failure (errors are logged by the owner)
							let _ = ExtensionMetadata::Merge::Fn(
								&ID.to_lowercase(),

								&Metadata,
							);

							#[cfg(feature = "ReactorExtensionMetadata")]
							// swallow-policy: justified: metadata merge returns the merged object; not a failure (errors are logged by the owner)
							let _ = ExtensionMetadata::Merge::Fn(
								&ID.to_lowercase(),

								&Metadata,
							)
							.await;

							// swallow-policy: justified: metadata merge returns the merged object; not a failure (errors are logged by the owner)
							let _ = crate::ExtensionManagement::Enablement::Metadata::Record::Merge::Fn(
								&ID.to_lowercase(),

								&Metadata,
							);

							// Profile membership follows the scope flip (upstream
							// toggleApplicationScope): the entry is recorded in
							// the profile that sent the toggle (its `extensions.json`
							// manifest) with the new `isApplicationScoped` metadata,
							// and removed from the profile manifest when it moves to
							// the application scope (it then lives in the default
							// profile), so a later profile-scoped `getInstalled`
							// lists exactly the profiles that own it.
							if let Some(ProfilePath) = Arguments.get(1).and_then(
								crate::ExtensionManagement::Profile::Location::Fn,
							) {
								if Toggled {
									// Moving to the application scope: record it on
									// the shared default profile view and drop it
									// from the profile that sent the toggle unless
									// that profile is the default (the shared root).
									let Default = std::path::PathBuf::from(format!(
										"{}/User/extensions.json",

										crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Get::Fn()
									));

									if ProfilePath != Default {
										let _ = crate::ExtensionManagement::Profile::Members::Remove(
											&ProfilePath,

											&[ID.to_lowercase()],
										);
									}

									if let Some(Location) = ProfileEntryLocation.clone() {
										let _ = crate::ExtensionManagement::Profile::Members::Add(
											&Default,

											&ID,

											&ProfileEntryVersion,

											&Location,

											Some(&Metadata),
										);
									}
								} else if let Some(Location) = ProfileEntryLocation.clone() {
									let _ = crate::ExtensionManagement::Profile::Members::Add(
										&ProfilePath,

										&ID,

										&ProfileEntryVersion,

										&Location,

										Some(&Metadata),
									);
								}
							}

							crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration::Fn();
						}

						dev_log!(
							"extensions",

							"{} toggled isApplicationScoped={} for {}",

							command,

							Toggled,

							super::super::Identity::ID_From_Value::Fn(&Updated).unwrap_or_default()
						);

						Some(Ok(Updated))
					},

					Other => Some(Ok(Other)),
				}
			},

			// Copies extension directories from one profile location to another
			// (the workbench's `copyExtensions(fromProfileLocation,
			// toProfileLocation)`): every source extension directory not yet
			// present in the target is copied recursively.
			"extensions:copyExtensions" => {
				let From = Arguments.first().and_then(|Each| PathExtraction::Fn::Fn(Each).ok());

				let To = Arguments.get(1).and_then(|Each| PathExtraction::Fn::Fn(Each).ok());

				match (From, To) {
					(Some(From), Some(To))

						if From != To && std::path::Path::new(&From).is_dir() =>
					{
						let TargetRoot = std::path::Path::new(&To);

						let mut Copied = 0usize;

						let mut Failure: Option<String> = None;

						if let Ok(Entries) = std::fs::read_dir(&From) {
							for Entry in Entries.flatten() {
								let Source = Entry.path();

								if !Source.is_dir() {
									continue;
								}

								let Target = TargetRoot.join(Entry.file_name());

								if Target.exists() {
									continue;
								}

								match super::super::Envelope::Copy_Directory::Fn(&Source, &Target) {
									Ok(()) => Copied += 1,

									Err(Why) => {
										Failure = Some(Why);

										break;
									},
								}
							}
						}

						match Failure {
							Some(Why) => Some(Err(Why)),

							None => {
								dev_log!(
									"extensions",

									"extensions:copyExtensions copied {} extension(s) into {}",

									Copied,

									To
								);

								Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")))
							},
						}
					},

					_ => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter"))),
				}
			},

			"extensions:cleanUp" => {
				let Directory =
					crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
						.join("cache")
						.join("extensions");

				let mut Removed = 0usize;

				if let Ok(Entries) = std::fs::read_dir(&Directory) {
					for Entry in Entries.flatten() {
						let Path = Entry.path();

						if Path.is_file() && std::fs::remove_file(&Path).is_ok() {
							Removed += 1;
						}
					}
				}

				dev_log!(
					"extensions",

					"extensions:cleanUp removed {} cached file(s)",

					Removed
				);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Extensions:ExtensionsRouter")))
			},

			"extensions:zip" => {
				let Extension = Arguments.first().cloned().unwrap_or(Value::Null);

				Some(crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionZIP::Fn::Fn(&Extension))
			},

			// The product-driven tips owner supplies the modelled sources
			// (config and executable tips); with no product tips data it answers
			// empty lists, exactly like upstream.
			"extensions:getConfigBasedTips"
			| "extensions:getImportantExecutableBasedTips"
			| "extensions:getOtherExecutableBasedTips" => {
				dev_log!(
					"extensions",

					"{} (product extension tips)",

					command
				);

				Some(
					crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionTipsService::Route(
						command,

						&Arguments,
					)
					.unwrap_or_else(|| {
						Err(format!(
							"{command} is not supported by this host: unknown \
							 extension tips method"
						))
					}),
				)
			},

			// Copy the requested extensions from one profile's extension
			// membership into another (the workbench's
			// `installExtensionsFromProfile(extensions, from, to)`): the source
			// profile's `extensions.json` manifest is scanned, matching entries
			// are copied into the target profile's manifest (the extension files
			// stay in the shared user extension root) and each is answered as an
			// `ILocalExtension` envelope.
			"extensions:installExtensionsFromProfile" => {
				let Requested = match Arguments.first() {
					Some(_) => super::super::Identity::IDs_From_Args::Fn(&Arguments[..1]),

					None => Vec::new(),
				};

				let From = Arguments.get(1).and_then(
					crate::ExtensionManagement::Profile::Location::Fn,
				);

				let To = Arguments.get(2).and_then(
					crate::ExtensionManagement::Profile::Location::Fn,
				);

				match (From, To) {
					(Some(From), Some(To)) if From != To => {
						let Known = crate::ExtensionManagement::Profile::Members::Scan(&From);

						let mut Installed:Vec<Value> = Vec::new();

						let mut Failure:Option<String> = None;

						for Entry in Known {
							let ID = match Entry
								.get("identifier")
								.and_then(|Identifier| Identifier.get("id"))
								.and_then(Value::as_str)

							{
								Some(ID) => ID.to_string(),

								None => continue,
							};

							if !Requested.is_empty()

								&& !Requested.iter().any(|Each| Each.eq_ignore_ascii_case(&ID))

							{
								continue;
							}

							let Location = Entry.get("location").cloned().unwrap_or(Value::Null);

							let Version = Entry
								.get("version")
								.and_then(Value::as_str)
								.unwrap_or("0.0.0")
								.to_string();

							let Metadata = Entry.get("metadata").and_then(|Fields| match Fields {
								Value::Object(Fields) => Some(Fields.clone()),

								_ => None,
							});

							let Added = crate::ExtensionManagement::Profile::Members::Add(
								&To,

								&ID,

								&Version,

								&Location,

								Metadata.as_ref(),
							);

							if Added.is_empty() {
								Failure = Some(format!(
									"extensions:installExtensionsFromProfile could not record {} in {}",

									ID,

									To.display()
								));

								break;
							}

							let Directory = Location
								.and_then(|Each| PathExtraction::Fn::Fn(&Each).ok())
								.map(std::path::PathBuf::from);

							let Manifest = Directory
								.as_deref()
								.and_then(|Path| std::fs::read_to_string(Path.join("package.json")).ok())
								.and_then(|Text| serde_json::from_str::<Value>(&Text).ok())
								.unwrap_or_else(|| {
									json!({ "publisher": "unknown", "name": "unknown" })
								});

							Installed.push(
								Directory
									.as_deref()
									.map(|Path| {
										super::super::Envelope::Local_Envelope::Fn(&ID, Path, Manifest)
									})
									.unwrap_or_else(|| json!({ "identifier": { "id": ID } })),
							);
						}

						match Failure {
							Some(Why) => Some(Err(Why)),

							None => {
								dev_log!(
									"extensions",

									"extensions:installExtensionsFromProfile \
									 installed {} extension(s) into {}",
									Installed.len(),

									To.display()
								);

								Some(Ok(Value::Array(Installed)))
							},
						}
					},

					_ => Some(Ok(Value::Array(Vec::new()))),
				}
			},

			// Install an unpacked extension directory: package it as a `.vsix`
			// (entries under `extension/`) and install it through the local
			// VSIX path.
			"extensions:installFromLocation" => {
				// `PathExtraction::Fn::Fn` decodes a `file://` URI, a Windows
				// `/C:/...` URI path and a `{ path }` object to a native path.
				let Location = Arguments
					.first()
					.and_then(|Each| PathExtraction::Fn::Fn(Each).ok());

				let Location = match Location {
					Some(Location) => Location,

					None => {
						return Some(Err(String::from(
							"extensions:installFromLocation requires a location",
						)));
					},
				};

				let Source = std::path::PathBuf::from(Location);

				// `installFromLocation(location, profileLocation)` sends the
				// profile URI as `Args[1]`, while an options object (if any)
				// carries `profileLocation`/`operation`; normalise both to
				// the options object `ExtensionInstall` reads.
				let Options = match Arguments.get(1) {
					Some(Value::Object(Fields))

						if Fields.contains_key("profileLocation")

							|| Fields.contains_key("operation") =>
					{
						Value::Object(Fields.clone())
					},

					Some(Value::Object(Fields))

						if Fields.contains_key("scheme")

							|| Fields.contains_key("path") =>
					{
						json!({ "profileLocation": Value::Object(Fields.clone()) })
					},

					_ => Value::Null,
				};

				match crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionZIP::Directory_To_VSIX::Fn(&Source) {
					Ok(URI) => {
						Some(
							ExtensionInstall::Fn::Fn(
								ApplicationHandle.clone(),

								RunTime.clone(),

								vec![URI, Options],
							)
							.await,
						)
					},

					Err(Why) => Some(Err(Why)),
				}
			},
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use Common::ExtensionManagement::ContractExtensionManagement as _;
use serde_json::{Value, json};

use crate::{
	ApplicationState::State::FeatureState::ExtensionMetadata,
	IPC::WindServiceHandlers::{
		ExtensionManagement::{
			Extension::{
				ExtensionGetManifest,
				ExtensionInstall,
				ExtensionInstall::Install_Options,
				ExtensionUninstall,
			},
			Extensions::{
				ExtensionsGet::Fn as ExtensionsGet,
				ExtensionsGetAll::Fn as ExtensionsGetAll,
				ExtensionsGetInstalled::Dispatch::Fn::Fn as ExtensionsGetInstalled,
				ExtensionsIsActive::Fn as ExtensionsIsActive,
			},
		},
		Shared::Utilities::{
			Path::PathExtraction,
			Wire::JSONValueHelpers::ArgString::Fn as ArgString,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Custom: typed custom dispatch bodies
//!
//! ## Contract
//!
//! - One public async function per `Common::IPC::Descriptor::Table::Custom_Targets()`
//!   row: the target module/export is `MountainIPCInvoke::Custom::<Name>` and the
//!   function takes the declared Context handles (`ApplicationHandle`/`RunTime`)
//!   plus `Arguments: Vec<Value>` when declared, returning `Result<Value, String>`.
//! - The bodies are moved from `DispatchRows` custom arms; dispatch order,
//!   cancellation, error text and acknowledgement semantics stay with
//!   `DispatchRows` (which delegates each custom arm to one function here).
//! - `DeriveHandler::Handler::Extract::Record::Dispatch::Verify_Custom_Targets`
//!   verifies every Descriptor CustomTarget maps to exactly one public async
//!   export and no unlisted public export exists in this module.
//!
//! ## Limits
//!
//! - Dispatch bodies only; wire matching, tier gates, fallbacks and ordering
//!   remain in `DispatchRows`.

/// Descriptor `CustomTarget` for wire `storage:compareAndSwap` (context `RunTime`, arguments `Arguments`).
pub async fn StorageCompare_And_Swap(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				dev_log!("storage-verbose", "{}", Store::Foundation::Vocabulary::IPC::Storage::Compare_And_Swap::Const);

		StorageCompareAndSwap(RunTime.clone(), Arguments).await
}

/// Descriptor `CustomTarget` for wire `mountain_get_configuration` (context `RunTime`, arguments `None`).
pub async fn mountain_get_configuration(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
				// Return the live effective configuration object: the merged
				// base, every open folder's workspaceFolder layer in index
				// order, and the in-memory `Memory` layer (shared read helper).
				let Config = crate::Environment::Workspace::ConfigurationProvider::Loading::Paths::EffectiveConfigurationForRead::Fn(
					RunTime.Environment.as_ref(),

					None,
				)
				.await
				.unwrap_or_else(|_| {
					RunTime
						.Environment
						.ApplicationState
						.Configuration
						.GetGlobalConfiguration()
				});

				Ok(Config)
}

/// Descriptor `CustomTarget` for wire `mountain_get_services_status` (context `None`, arguments `None`).
pub async fn mountain_get_services_status() -> Result<Value, String> {
				let CocoonConnected =
					Vine::Client::Connection::IsClientConnected::Fn("cocoon-main");

				Ok(json!({
					"cocoon": { "connected": CocoonConnected },
					"vine": { "running": true }
				}))
}

/// Descriptor `CustomTarget` for wire `mountain_get_state` (context `RunTime`, arguments `None`).
pub async fn mountain_get_state(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
				let FolderCount = RunTime
					.Environment
					.ApplicationState
					.Workspace
					.GetWorkSpaceFolders()
					.len();

				Ok(json!({
					"workspace": { "folderCount": FolderCount },
					"activeDocument": RunTime.Environment.ApplicationState.Workspace.GetActiveDocumentURI()
				}))
}

/// Descriptor `CustomTarget` for wire `showOpenDialog` (context `ApplicationHandle`, arguments `Arguments`).
pub async fn showOpenDialog(ApplicationHandle: AppHandle, Arguments: Vec<Value>) -> Result<Value, String> {
				match NativeShowOpenDialog(ApplicationHandle.clone(), Arguments)
					.await
				{
					Ok(Response) => {
						let Paths = M!(Response
							|> Key("filePaths")
							|> Listed
							|> Map(|V| V.clone())
							|> Default);

						Ok(Value::Array(Paths))
					},

					Err(Error) => Err(Error),
				}
}

/// Descriptor `CustomTarget` for wire `showSaveDialog` (context `ApplicationHandle`, arguments `Arguments`).
pub async fn showSaveDialog(ApplicationHandle: AppHandle, Arguments: Vec<Value>) -> Result<Value, String> {
				UserInterfaceShowSaveDialog(
					ApplicationHandle.clone(),

					Arguments,
				)
				.await
}

/// Descriptor `CustomTarget` for wire `tree.checkboxChanged` (context `ApplicationHandle, RunTime`, arguments `Arguments`).
pub async fn tree_checkboxChanged(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				crate::IPC::WindServiceHandlers::Editor::TreeView::Change::CheckboxChanged::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
}

/// Descriptor `CustomTarget` for wire `tree.hasResolve` (context `ApplicationHandle, RunTime`, arguments `Arguments`).
pub async fn tree_hasResolve(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				crate::IPC::WindServiceHandlers::Editor::TreeView::Resolve::HasResolve::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
}

/// Descriptor `CustomTarget` for wire `sky:replay-events` (context `ApplicationHandle, RunTime`, arguments `None`).
pub async fn sky_replay_events(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
				SkyReplayEvents(ApplicationHandle.clone(), RunTime.clone())
					.await
}

/// Descriptor `CustomTarget` for wire `sky:comments:snapshot` (context `RunTime`, arguments `None`).
pub async fn sky_comments_snapshot(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
Ok(
				crate::Environment::CommentsProvider::CommentsSnapshot::Fn(
					&RunTime.Environment,
				),
			)
}

/// Descriptor `CustomTarget` for wire `sky:notebook:closed` (context `RunTime`, arguments `Arguments`).
pub async fn sky_notebook_closed(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let Direct = ArgStringOr(&Arguments, 0, "");

				let URIValue = if !Direct.is_empty() {
					json!(Direct)
				} else {
					Arguments
						.first()
						.and_then(|Item| Item.get("uri"))
						.cloned()
						.unwrap_or(Value::Null)
				};

				if !URIValue.is_null() {
					M!(crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::CloseNotebook::Fn(
						&RunTime,

						json!([{ "uri": URIValue }]),
					)
					.await |> Best_Effort(|Error| Hosted::Diagnostic_Log!(
							Hosted::Diagnostic::Code::MountainNotebookCloseEffectFailed,

							"sky:notebook:closed effect failed: {}",

							Error;

							"error" => Error,

							"method" => "sky:notebook:closed"
						)));
				}

				Discard::Ack::Fn(Reason::New("Sky:NotebookClosed"))
}

/// Descriptor `CustomTarget` for wire `sky:notebook:provideKernelSourceActions` (context `RunTime`, arguments `Arguments`).
pub async fn sky_notebook_provideKernelSourceActions(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let Handle = ArgStringOr(&Arguments, 0, "");

				let Handle = if Handle.is_empty() {
					Arguments
						.first()
						.and_then(|Item| Item.get("handle"))
						.and_then(|Handle| {
							Handle.as_str().map(str::to_string).or_else(
								|| {
									Handle
										.as_u64()
										.map(|Each| Each.to_string())
								},
							)
						})
						.unwrap_or_default()
				} else {
					Handle
				};

				if Handle.is_empty() {
					Ok(json!([]))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::ProvideKernelSourceActions::Fn(
						&RunTime,

						&Handle,
					)
					.await
				}
}

/// Descriptor `CustomTarget` for wire `sky:notebook:provideVariables` (context `RunTime`, arguments `Arguments`).
pub async fn sky_notebook_provideVariables(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let Handle = ArgStringOr(&Arguments, 0, "");

				let RequestID = ArgStringOr(&Arguments, 1, "");

				let NotebookURI = Arguments
					.get(2)
					.cloned()
					.filter(|Value| !Value.is_null())
					.or_else(|| {
						Arguments
							.first()
							.and_then(|Item| {
								Item.get("notebookURI").or_else(|| Item.get("notebookUri")).cloned()
							})
					})
					.unwrap_or(Value::Null);

				let ParentID =
					Arguments.get(3).cloned().unwrap_or(Value::Null);

				let Kind = ArgStringOr(&Arguments, 4, "named");

				let Start = Arguments
					.get(5)
					.and_then(Value::as_u64)
					.unwrap_or(0);

				if Handle.is_empty()

					|| RequestID.is_empty()

					|| NotebookURI.is_null()

				{
					Ok(json!([]))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::ProvideVariables::Fn(
						&RunTime,

						&Handle,

						&RequestID,

						NotebookURI,

						ParentID,

						if Kind.is_empty() {
							"named"
						} else {
							Kind.as_str()
						},

						Start,
					)
					.await
				}
}

/// Descriptor `CustomTarget` for wire `sky:notebook:postRendererMessage` (context `RunTime`, arguments `Arguments`).
pub async fn sky_notebook_postRendererMessage(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let EditorID = ArgStringOr(&Arguments, 0, "");

				let RendererID = ArgStringOr(&Arguments, 1, "");

				let Message = ArgVal(&Arguments, 2);

				if EditorID.is_empty() && RendererID.is_empty() {
					Discard::Ack::Fn(Reason::New(
						"Sky:NotebookPostRendererMessage",
					))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::PostRendererMessage::Fn(
						&RunTime,

						&EditorID,

						&RendererID,

						Message,
					)
					.await
				}
}

/// Descriptor `CustomTarget` for wire `sky:test:refresh` (context `RunTime`, arguments `Arguments`).
pub async fn sky_test_refresh(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let Direct = ArgStringOr(&Arguments, 0, "");

				let ControllerID = if Direct.is_empty() {
					Arguments
						.first()
						.and_then(|Item| Item.get("controllerID"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string()
				} else {
					Direct
				};

				if ControllerID.is_empty() {
					Err(
						"sky:test:refresh requires a controllerID".to_string()
					)
				} else {
					match Common::Testing::QualityTesting::RefreshTestController(
						&*RunTime.Environment,

						ControllerID,
					)
					.await
					{
						Ok(_) => Ok(json!(true)),

						Err(Error) => {
							Err(format!("test refresh failed: {:?}", Error))
						},
					}
				}
}

/// Descriptor `CustomTarget` for wire `sky:editor:selectionChanged` (context `RunTime`, arguments `Arguments`).
pub async fn sky_editor_selectionChanged(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let URI = M!(Arguments
					|> First
					|> Child("uri")
					|> Texted
					|> Default)
				.to_string();

				let Selections = M!(Arguments
					|> First
					|> Child("selections")
					|> Clone
					|> Or(Value::Array(Vec::new())));

				dev_log!("model", "[SelectionChanged] uri={}", URI);

				// Store on workspace state
				match URI.is_empty() {
					false => {
						#[cfg(not(feature = "ReactorWorkspaceState"))]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()));

						#[cfg(feature = "ReactorWorkspaceState")]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
							.await;
					},

					true => {},
				}

				let ViewColumn = M!(Arguments
					|> First
					|> Child("viewColumn")
					|> Numbered
					|> Or(1));

				// Forward to Cocoon - include viewColumn so extensions
				// calling `activeTextEditor.viewColumn` see the correct
				// pane number in split-editor layouts.
				let Payload = json!({ "uri": URI, "selections": Selections, "viewColumn": ViewColumn });

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"window.didChangeTextEditorSelection".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:SelectionForwarded"))
}

/// Descriptor `CustomTarget` for wire `sky:model:contentChanged` (context `RunTime`, arguments `Arguments`).
pub async fn sky_model_contentChanged(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let Payload = ArgVal(&Arguments, 0);

				let URI =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				match URI.is_empty() {
					false => {
						let Version = M!(Payload
							|> Key("version")
							|> Signed
							|> Or(1));

						match ParseModelChangeBatches(&Payload, Version) {
							Some(Batches) => {
								let mut AppliedAny = false;

								let mut UpdateBatches = |_:&str,

														 Document:&mut crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO| {
									for (BatchVersion, Changes) in &Batches {
										let ZeroBased =
											ToZeroBasedModelChanges(Changes);

										match Document.ApplyChanges(
											*BatchVersion,
											&ZeroBased,

											true,
										) {
											Ok(crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::DocumentStateDTOApplyOutcome::Applied) => {
												AppliedAny = true;
											}

											Ok(crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::DocumentStateDTOApplyOutcome::Stale) => {
												dev_log!(
													"model",

													"warn: [sky:model:contentChanged] stale batch v{} for {}",

													BatchVersion,

													URI
												);
											}

											Err(Error) => {
												dev_log!(
													"model",

													"error: [sky:model:contentChanged] delta apply failed for {}: {:?}",

													URI,

													Error
												);
											}
										}
									}

									if AppliedAny {
										if Version > Document.Version {
											Document.Version = Version;
										}

										Document.IsDirty = true;
									}

									ContentChangedIsDirty(Some(&*Document))
								};

								#[cfg(not(feature = "ReactorDocuments"))]
								let Tracked = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), |Key:&String, Document| {
										UpdateBatches(Key.as_str(), Document)
									});

								#[cfg(feature = "ReactorDocuments")]
								let Tracked = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), UpdateBatches)
									.await;

								let IsDirty = match Tracked {
									Some(IsDirty) => IsDirty,

									None => {
										// Mountain does not track this URI,
										// but Cocoon may; still forward.
										AppliedAny = true;

										ContentChangedIsDirty(None)
									},
								};

								match AppliedAny {
									true => {
										let Events:Vec<Value> = Batches
											.iter()
											.map(|(BatchVersion, Changes)| {
												json!([
													{ "external": URI.clone(), "$mid": 1 },

													ContentDeltaEventData(
														json!(Changes),

														*BatchVersion,
														IsDirty
													)
												])
											})
											.collect();

										Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
											// Send in order: later batches'
											// ranges assume earlier ones
											// applied to Cocoon's model.
											for Event in Events {
												NotifyCocoon!(
													"cocoon-main".to_string(),

													"$acceptModelChanged".to_string(),

													Event
												);
											}
										}).expect("Hosted::Execution spawn requires a Tokio runtime");
									}

									false => {
										dev_log!(
											"model",

											"warn: [sky:model:contentChanged] ignored stale delta for {} at version {}",

											URI,

											Version
										);
									},
								}
							}

							None => {
								let Content = M!(Payload
									|> Key("content")
									|> Texted
									|> Or("")
									|> Genic);

								// Update in-memory document state. The dirty flag
								// Cocoon is told comes from that state, not a
								// literal.
								let mut UpdateContent = |_:&str,

														 Document:&mut crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO| {
									Document.Version = Version;

									Document.Lines.clear();

									Document.Lines.extend(
										Content.lines().map(str::to_owned),
									);

									Document.IsDirty = true;

									ContentChangedIsDirty(Some(&*Document))
								};

								#[cfg(not(feature = "ReactorDocuments"))]
								let IsDirty = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), |Key:&String, Document| {
										UpdateContent(Key.as_str(), Document)
									})
									.unwrap_or_else(|| {
										ContentChangedIsDirty(None)
									});

								#[cfg(feature = "ReactorDocuments")]
								let IsDirty = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), UpdateContent)
									.await
									.unwrap_or_else(|| {
										ContentChangedIsDirty(None)
									});

								// Notify Cocoon so onDidChangeTextDocument fires in
								// extensions.
								let Payload2 = json!([
									{ "external": URI.clone(), "$mid": 1 },

									ContentReplacedEventData(
										&Content,

										Version,

										IsDirty
									)
								]);

								Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
									NotifyCocoon!(
										"cocoon-main".to_string(),

										"$acceptModelChanged".to_string(),

										Payload2
									);
								}).expect("Hosted::Execution spawn requires a Tokio runtime");
							},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Sky:ModelContentForwarded"))
}

/// Descriptor `CustomTarget` for wire `sky:editor:activeChanged` (context `ApplicationHandle, RunTime`, arguments `Arguments`).
pub async fn sky_editor_activeChanged(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let Payload = ArgVal(&Arguments, 0);

				let URI =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				dev_log!("model", "[ActiveEditorChanged] uri={}", URI);

				match URI.is_empty() {
					false => {
						#[cfg(not(feature = "ReactorWorkspaceState"))]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()));

						#[cfg(feature = "ReactorWorkspaceState")]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
							.await;
					},

					true => {},
				}

				// Canonical renderer event (SkyEvent.EditorActiveChanged)
				// so Wind's Editor layer tracks the
				// active editor.
				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://editor/active-changed", Payload.clone());

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"window.didChangeActiveTextEditor".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				// Fire onLanguage:<id> activation event for the newly
				// active editor so extensions that gate on the language
				// type (e.g. Rust Analyzer, ESLint, Prettier) activate
				// without needing an explicit `$activateByEvent` call from
				// the workbench. The languageID is looked up from the
				// in-memory document registry; unknown URIs are skipped.
				match URI.is_empty() {
					false => {
						match RunTime
							.Environment
							.ApplicationState
							.Feature
							.Documents
							.Get(&URI)
							.map(|Document| Document.LanguageIdentifier.clone())

						{
							Some(LanguageID) => {
								match LanguageID.is_empty()

									|| LanguageID == "plaintext"
								{
									true => {},

									false => {
										dev_log!(
											"extensions",

											"onLanguage:{} activation for \
											 uri={}",
											LanguageID,

											URI
										);

										NotifyCocoon!(
												"cocoon-main".to_string(),

												"$activateByEvent".to_string(),

												json!({ "activationEvent": format!("onLanguage:{}", LanguageID) })
											);
									},
								}
							},

							None => {},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Sky:ActiveEditorForwarded"))
}

/// Descriptor `CustomTarget` for wire `sky:editor:visibleChanged` (context `None`, arguments `Arguments`).
pub async fn sky_editor_visibleChanged(Arguments: Vec<Value>) -> Result<Value, String> {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptVisibleEditorsChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:VisibleEditorsForwarded"))
}

/// Descriptor `CustomTarget` for wire `sky:editor:tabsChanged` (context `RunTime`, arguments `Arguments`).
pub async fn sky_editor_tabsChanged(RunTime: Arc<ApplicationRunTime>, Arguments: Vec<Value>) -> Result<Value, String> {
				let Payload = ArgVal(&Arguments, 0);

				let Groups = NormalizeSkyTabGroups(&Payload);

				let State = &RunTime
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Notifications = ApplySkyTabSnapshot(State, &Groups);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						for (Method, Body) in Notifications {
							NotifyCocoon!(
								"cocoon-main".to_string(),

								Method,

								Body
							);
						}
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:TabsForwarded"))
}

/// Descriptor `CustomTarget` for wire `sky:editor:visibleRangesChanged` (context `None`, arguments `Arguments`).
pub async fn sky_editor_visibleRangesChanged(Arguments: Vec<Value>) -> Result<Value, String> {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptVisibleRangesChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:VisibleRangesForwarded"))
}

/// Descriptor `CustomTarget` for wire `sky:editor:optionsChanged` (context `None`, arguments `Arguments`).
pub async fn sky_editor_optionsChanged(Arguments: Vec<Value>) -> Result<Value, String> {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorOptionsChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:OptionsForwarded"))
}

/// Descriptor `CustomTarget` for wire `sky:editor:diffInformationChanged` (context `None`, arguments `Arguments`).
pub async fn sky_editor_diffInformationChanged(Arguments: Vec<Value>) -> Result<Value, String> {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorDiffInformationChanged"
								.to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:DiffInformationForwarded"))
}

/// Descriptor `CustomTarget` for wire `sky:editor:viewColumnChanged` (context `None`, arguments `Arguments`).
pub async fn sky_editor_viewColumnChanged(Arguments: Vec<Value>) -> Result<Value, String> {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorViewColumnChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:ViewColumnForwarded"))
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Command::{Executor, Executor::CommandExecutor as _},
	Configuration::{
		DTO::{Overrides, Target},
		Inspector::ConfigurationInspector as _,
		Provider::ConfigurationProvider as _,
	},
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::ContractExtensionManagement as _,
	FileSystem::{Reader, Writer},
	IPC::SkyEvent,
	LanguageFeature::{DTO::Position, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
};

use Sky::Fn::Fn as SkyReplayEvents;

use TreeView::Query::Fn::Fn as TreeGetChildren;

use Update::{
	ApplySpecificUpdate::Fn as UpdateApplySpecificUpdate,
	ApplyUpdate::Fn as UpdateApplyUpdate,
	CheckForUpdates::Fn as UpdateCheckForUpdates,
	DownloadUpdate::Fn as UpdateDownloadUpdate,
	GetInitialState::Fn as UpdateGetInitialState,
	IsLatestVersion::Fn as UpdateIsLatestVersion,
	QuitAndInstall::Fn as UpdateQuitAndInstall,
};

use Commands::{Execute::Fn as CommandsExecute, GetAll::Fn as CommandsGetAll};

use Encryption::{Decrypt::Fn as Decrypt, Encrypt::Fn as Encrypt};

use Extensions::{
	ExtensionsGet::Fn as ExtensionsGet,
	ExtensionsGetAll::Fn as ExtensionsGetAll,
	ExtensionsGetInstalled::Dispatch::Fn::Fn as ExtensionsGetInstalled,
	ExtensionsIsActive::Fn as ExtensionsIsActive,
};

use FileSystem::{
	Managed::{
		Read::{
			FileReadBinary::Fn as FileReadBinary,
		},
		Write::{
			FileWriteBinary::Fn as FileWriteBinary,
		},
	},
	Native::{
		Descriptor::{
			FileCloseFd::Fn as FileCloseFd,
			FileOpenFd::Dispatch::Fn::Fn as FileOpenFd,
			FileReadFd::Fn as FileReadFd,
			FileRenameAtomic::Fn as FileRenameAtomic,
			FileWriteFd::Fn::Fn as FileWriteFd,
		},
		File::{
			FileCloneNative::Fn as FileCloneNative,
			FileDeleteNative::Fn as FileDeleteNative,
			FileExistsNative::Fn as FileExistsNative,
			FileMkdirNative::Fn as FileMkdirNative,
			FileReaddirNative::Fn as FileReaddirNative,
			FileReadNative::Fn as FileReadNative,
			FileRealpath::Fn as FileRealpath,
			FileRenameNative::Fn as FileRenameNative,
			FileStatNative::Fn as FileStatNative,
			FileUnwatch::Fn as FileUnwatch,
			FileWatch::Fn::Fn as FileWatch,
			FileWriteNative::Fn as FileWriteNative,
		},
	},
};

use crate::Environment::Workspace::ConfigurationProvider::UpdateValue::{
	CaptureSavedConfiguration::Fn as CaptureSavedConfiguration,
	NotifySavedConfiguration::Fn as NotifySavedConfiguration,
	PendingFdConfigurationSave::{
		Record as RecordPendingFdConfigurationSave,
		Take as TakePendingFdConfigurationSave,
	},
};


use NativeHost::{
	Clipboard::{
		ClipboardHas::Fn as NativeHasClipboard,
		ClipboardReadBuffer::Fn as NativeReadClipboardBuffer,
		ClipboardReadFindText::Fn as NativeReadClipboardFindText,
		ClipboardReadImage::Fn as NativeReadImage,
		ClipboardReadText::Fn as NativeReadClipboardText,
		ClipboardTriggerPaste::Fn as NativeTriggerPaste,
		ClipboardWriteBuffer::Fn as NativeWriteClipboardBuffer,
		ClipboardWriteFindText::Fn as NativeWriteClipboardFindText,
		ClipboardWriteText::Fn as NativeWriteClipboardText,
	},
	Host::{
		Info::{
			GetColorScheme::Fn::Fn as NativeGetColorScheme,
			GetEnvironmentPaths::Fn as NativeGetEnvironmentPaths,
			IsRunningUnderARM64Translation::Fn as NativeIsRunningUnderARM64Translation,
			OSProperties::Fn::Fn as NativeOSProperties,
			OSStatistics::Fn::Fn as NativeOSStatistics,
		},
		Process::{
			Exit::Fn as Exit,
			KillProcess::Fn as KillProcess,
			Quit::Fn as Quit,
			Relaunch::Fn as Relaunch,
			Reload::Fn::Fn as Reload,
		},
	},
	Shell::{
		Dialog::{
			PickFolder::Fn as NativePickFolder,
			ShowMessageBox::Fn as NativeShowMessageBox,
			ShowOpenDialog::Fn as NativeShowOpenDialog,
			ShowSaveDialog::Fn as NativeShowSaveDialog,
			ShowSaveDialogUI::Fn as UserInterfaceShowSaveDialog,
		},
		Install::{
			InstallShellCommand::Dispatch::Fn::Fn as InstallShellCommand,
			UninstallShellCommand::Fn::Fn as UninstallShellCommand,
		},
		Open::{
			MoveItemToTrash::Fn as NativeMoveItemToTrash,
			OpenDevTools::Fn as OpenDevTools,
			OpenExternal::Dispatch::Fn::Fn as OpenExternal,
			ShowItemInFolder::Fn as ShowItemInFolder,
			ToggleDevTools::Fn as ToggleDevTools,
		},
		Port::{
			FindFreePort::Fn as NativeFindFreePort,
		},
	},
};

use Search::{
	FindFiles::Fn as SearchFindFiles,
	FindInFiles::Fn::Fn as SearchFindInFiles,
};

use UI::{
	Decorations::{
		DecorationsClear::Fn as DecorationsClear,
		DecorationsGet::Fn as DecorationsGet,
		DecorationsGetMany::Fn as DecorationsGetMany,
		DecorationsSet::Fn as DecorationsSet,
	},
	Keybinding::{
		KeybindingAdd::Fn as KeybindingAdd,
		KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
		KeybindingGetAll::Fn as KeybindingGetAll,
		KeybindingLookup::Fn as KeybindingLookup,
		KeybindingRemove::Fn as KeybindingRemove,
		KeybindingResolve::Fn::Fn as KeybindingResolve,
	},
	Progress::{
		ProgressBegin::Fn as ProgressBegin,
		ProgressEnd::Fn as ProgressEnd,
		ProgressReport::Fn as ProgressReport,
	},
	QuickInput::{
		QuickInputShowInputBox::Fn as QuickInputShowInputBox,
		QuickInputShowQuickPick::Fn as QuickInputShowQuickPick,
	},
	Themes::{
		ThemesGetActive::Fn as ThemesGetActive,
		ThemesList::Fn as ThemesList,
		ThemesSet::Fn as ThemesSet,
	},
	WorkingCopy::{
		WorkingCopyGetAllDirty::Fn as WorkingCopyGetAllDirty,
		WorkingCopyGetDirtyCount::Fn as WorkingCopyGetDirtyCount,
		WorkingCopyIsDirty::Fn as WorkingCopyIsDirty,
		WorkingCopySetDirty::Fn as WorkingCopySetDirty,
	},
};

use Utilities::{
	Path::{
		ApplicationRoot::{
			Get::Fn as get_static_application_root,
			Set::Fn as set_static_application_root,
		},
		FiddeeRoot::Fn as FiddeeRoot,
		PathExtraction::{
			Fn::Fn as extract_path_from_arg,
			PercentDecode::Fn as PercentDecode,
		},
		RecentlyOpened::{
			Mutate::Fn as MutateRecentlyOpened,
			Path::Fn as RecentlyOpenedPath,
			Read::Fn as ReadRecentlyOpened,
		},
		UserdataDir::{
			Ensure::Fn as ensure_userdata_dirs,
			Get::Fn as get_userdata_base_dir,
			Set::Fn as set_userdata_base_dir,
		},
	},
	Wire::{
		ChannelPriority::Fn as ResolveChannelPriority,
		MetadataEncoding::Fn as metadata_to_istat,
	},
};

use Echo::Task::Priority::TaskPriorityEnum as EchoPriority;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{
	ArgBool::Fn as ArgBool,
	ArgBoolTrue::Fn as ArgBoolTrue,
	ArgF64::Fn as ArgF64,
	ArgI64::Fn as ArgI64,
	ArgStr::Fn as ArgStr,
	ArgString::Fn as ArgString,
	ArgStringOr::Fn as ArgStringOr,
	ArgVal::Fn as ArgVal,
	Fn::Fn as v_str,
	ReqString::Fn as ReqString,
};

use Store::Foundation::Discard::{self, Reason::DiscardReasonRow as Reason};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Manager};

use crate::IPC::WindServiceHandlers::{
	Editor::{
		Configuration::EnvironmentGet::Fn as EnvironmentGet,
		Model::Document::ModelUpdateContent::{
			ContentDeltaEventData::Fn as ContentDeltaEventData,
			ContentReplacedEventData::Fn as ContentReplacedEventData,
		},
		Secrets::Operations::SecretsWorkbench::Fn as SecretsWorkbench,
		Storage::{
			StorageDelete::Fn as StorageDelete,
			StorageGet::Fn as StorageGet,
			StorageGetItems::Fn as StorageGetItems,
			StorageIsUsed::Fn::Fn as StorageIsUsed,
			StorageKeys::Fn as StorageKeys,
			StorageSet::Fn as StorageSet,
			StorageUpdateItems::Fn as StorageUpdateItems,
			StorageCompareAndSwap::Fn as StorageCompareAndSwap,
		},
	},
	Workspace::{
		Keybinding::route as KeybindingRoute,
		Themes::route as ThemesRoute,
	},
};

use crate::IPC::WindServiceHandlers::{
	Dispatch::*,
	Editor::*,
	ExtensionManagement::*,
	Native::*,
	Process::*,
	Shared::*,
	SourceControl::*,
	Telemetry::*,
	UserData::*,
	Workspace::*,
};

use crate::IPC::WindServiceHandlers::GitHub::{
	AcquireAnonymousClient as GitHubAcquireAnonymousClient,
	AcquireClient as GitHubAcquireClient,
	CancelRequest as GitHubCancelRequest,
	CredentialsGetToken as GitHubCredentialsGetToken,
	CredentialsResolveClient as GitHubCredentialsResolveClient,
	ReleaseClient as GitHubReleaseClient,
	Request as GitHubRequest,
};

use crate::IPC::WindServiceHandlers::LocalTranscription::{
	Cancel as LocalTranscriptionCancel,
	GetModelStatus as LocalTranscriptionGetModelStatus,
	ImportModel as LocalTranscriptionImportModel,
	PushAudio as LocalTranscriptionPushAudio,
	Start as LocalTranscriptionStart,
	Stop as LocalTranscriptionStop,
};

use crate::IPC::WindServiceHandlers::LanguageModelEndpoint::{
	Complete as LanguageModelEndpointComplete,
	Describe as LanguageModelEndpointDescribe,
};

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::StateApplicationState as ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast::Fn as UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

use super::super::super::{
	Invoke::LoggerMessage::Fn as LoggerMessage,
	Model::{
		ContentChangedIsDirty::Fn as ContentChangedIsDirty,
		ParseModelChangeBatches::Fn as ParseModelChangeBatches,
		ToZeroBasedModelChanges::Fn as ToZeroBasedModelChanges,
	},
	Tab::{
		ApplySkyTabSnapshot::Fn as ApplySkyTabSnapshot,
		NormalizeSkyTabGroups::Fn as NormalizeSkyTabGroups,
	},
	Tier::Routing::FamilyRoutesToNode::Fn as FamilyRoutesToNode,
};

use bbtree::unsync::BBTreeMap;
